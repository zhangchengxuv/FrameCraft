use crate::font_engine::{draw_tracked_text, measure_tracked, FontRole, TextAlign};
use crate::layout::ComputedLayout;
use crate::logos::rasterize_logo;
use crate::model::{
    FrameSettings, PhotoItem, WatermarkColorMode, WatermarkPos, WatermarkSettings, WatermarkStyle,
};
use image::RgbaImage;
use tiny_skia::{
    Color, FillRule, FilterQuality, Paint, PathBuilder, Pixmap, PixmapPaint, Rect, Stroke,
    Transform,
};

fn has_cjk(s: &str) -> bool {
    s.chars().any(|c| ('\u{3040}'..='\u{9FFF}').contains(&c))
}

/// 采样水印落点局部区域的平均亮度，驱动智能反色
fn sample_local_lum(img: &RgbaImage, pos: WatermarkPos) -> f32 {
    let (w, h) = img.dimensions();
    let (rx0, ry0, rw, rh) = match pos {
        WatermarkPos::TopLeft => (0.03, 0.03, 0.28, 0.22),
        WatermarkPos::TopRight => (0.68, 0.03, 0.28, 0.22),
        WatermarkPos::BottomLeft => (0.03, 0.74, 0.28, 0.22),
        WatermarkPos::BottomCenter => (0.35, 0.74, 0.30, 0.22),
        WatermarkPos::Center | WatermarkPos::Tiled => (0.25, 0.25, 0.50, 0.50),
        WatermarkPos::BottomRight => (0.68, 0.74, 0.28, 0.22),
    };
    let x0 = (w as f32 * rx0) as u32;
    let y0 = (h as f32 * ry0) as u32;
    let x1 = ((w as f32 * (rx0 + rw)) as u32).min(w);
    let y1 = ((h as f32 * (ry0 + rh)) as u32).min(h);
    let sx = ((x1 - x0) / 16).max(1);
    let sy = ((y1 - y0) / 16).max(1);

    let mut sum = 0.0f64;
    let mut cnt = 0u64;
    for y in (y0..y1).step_by(sy as usize) {
        for x in (x0..x1).step_by(sx as usize) {
            let p = img.get_pixel(x, y);
            sum += 0.2126 * p[0] as f64 + 0.7152 * p[1] as f64 + 0.0722 * p[2] as f64;
            cnt += 1;
        }
    }
    (sum / cnt.max(1) as f64) as f32
}

fn resolve_wm_colors(wm: &WatermarkSettings, local_lum: f32) -> ([u8; 3], [u8; 3], bool) {
    match wm.color_mode {
        WatermarkColorMode::White => ([250, 249, 246], [210, 210, 212], true),
        WatermarkColorMode::Black => ([24, 26, 31], [95, 98, 108], false),
        WatermarkColorMode::Gold => ([223, 192, 128], [198, 170, 114], true),
        WatermarkColorMode::Cinnabar => ([186, 50, 42], [186, 50, 42], false),
        WatermarkColorMode::Custom => (wm.custom_color, wm.custom_color, true),
        WatermarkColorMode::Auto => {
            if wm.style == WatermarkStyle::CinnabarSeal {
                ([186, 50, 42], [250, 245, 236], false)
            } else if wm.style == WatermarkStyle::FilmDateStamp {
                ([255, 91, 44], [255, 165, 115], true)
            } else if wm.style == WatermarkStyle::LiveCapsule {
                ([248, 250, 252], [206, 212, 222], true)
            } else if local_lum < 138.0 {
                ([250, 249, 246], [212, 214, 218], true)
            } else {
                ([24, 26, 31], [92, 96, 105], false)
            }
        }
    }
}

fn compact_specs(photo: &PhotoItem, prefer_35mm: bool) -> String {
    let fl = if prefer_35mm && !photo.exif.focal_length_35mm.is_empty() {
        &photo.exif.focal_length_35mm
    } else if !photo.exif.focal_length.is_empty() {
        &photo.exif.focal_length
    } else {
        &photo.exif.focal_length_35mm
    };
    let mut parts = Vec::new();
    if !fl.is_empty() {
        parts.push(fl.as_str());
    }
    if !photo.exif.aperture.is_empty() {
        parts.push(photo.exif.aperture.as_str());
    }
    if !photo.exif.shutter_speed.is_empty() {
        parts.push(photo.exif.shutter_speed.as_str());
    }
    if !photo.exif.iso.is_empty() {
        parts.push(photo.exif.iso.as_str());
    }
    parts.join(" · ")
}

fn film_date_text(photo: &PhotoItem, custom: &str) -> String {
    if !custom.trim().is_empty() && custom.chars().any(|c| c.is_ascii_digit()) {
        return custom.trim().to_string();
    }
    if let Some(ref iso) = photo.exif.date_iso {
        let p: Vec<&str> = iso.split(['-', ':', ' ']).collect();
        if p.len() >= 3 && p[0].len() >= 4 {
            return format!("'{}  {}  {}", &p[0][2..4], p[1], p[2]);
        }
    }
    let parts: Vec<&str> = photo.exif.date_taken.split(['.', '-', '/']).collect();
    if parts.len() >= 3 && parts[0].len() >= 4 {
        return format!("'{}  {}  {}", &parts[0][2..4], parts[1], parts[2]);
    }
    "'26  12  14".to_string()
}

fn build_rounded_rect(x: f32, y: f32, w: f32, h: f32, r: f32) -> Option<tiny_skia::Path> {
    let r = r.min(w * 0.5).min(h * 0.5).max(0.0);
    if r <= 0.5 {
        return Rect::from_xywh(x, y, w, h).map(PathBuilder::from_rect);
    }
    let mut pb = PathBuilder::new();
    let k = r * 0.55228475;
    pb.move_to(x + r, y);
    pb.line_to(x + w - r, y);
    pb.cubic_to(x + w - r + k, y, x + w, y + r - k, x + w, y + r);
    pb.line_to(x + w, y + h - r);
    pb.cubic_to(x + w, y + h - r + k, x + w - r + k, y + h, x + w - r, y + h);
    pb.line_to(x + r, y + h);
    pb.cubic_to(x + r - k, y + h, x, y + h - r + k, x, y + h - r);
    pb.line_to(x, y + r);
    pb.cubic_to(x, y + r - k, x + r - k, y, x + r, y);
    pb.close();
    pb.finish()
}

fn fill_rect(pm: &mut Pixmap, x: f32, y: f32, w: f32, h: f32, rgba: [u8; 4]) {
    let Some(rect) = Rect::from_xywh(x, y, w, h) else {
        return;
    };
    let mut paint = Paint::default();
    paint.set_color(Color::from_rgba8(rgba[0], rgba[1], rgba[2], rgba[3]));
    paint.anti_alias = true;
    pm.fill_rect(rect, &paint, Transform::identity(), None);
}

fn stroke_circle(pm: &mut Pixmap, cx: f32, cy: f32, r: f32, sw: f32, rgba: [u8; 4]) {
    let Some(path) = PathBuilder::from_circle(cx, cy, r) else {
        return;
    };
    let mut paint = Paint::default();
    paint.set_color(Color::from_rgba8(rgba[0], rgba[1], rgba[2], rgba[3]));
    paint.anti_alias = true;
    let stroke = Stroke { width: sw, ..Stroke::default() };
    pm.stroke_path(&path, &paint, &stroke, Transform::identity(), None);
}

/// 生成单个艺术水印离屏 Pixmap（便于统一做不透明度、旋转与平铺）
fn build_stamp_pixmap(
    wm: &WatermarkSettings,
    settings: &FrameSettings,
    photo: &PhotoItem,
    base_size: f32,
    prim: [u8; 3],
    sec: [u8; 3],
    is_light: bool,
) -> Option<Pixmap> {
    let main_text = if wm.text.trim().is_empty() {
        if photo.exif.model.is_empty() { "FrameCraft" } else { photo.exif.model.as_str() }
    } else {
        wm.text.trim()
    };
    let sub_text = wm.subtext.trim();
    let specs = compact_specs(photo, settings.fields.prefer_35mm);

    let pcol = [prim[0], prim[1], prim[2], 255];
    let scol = [sec[0], sec[1], sec[2], 210];
    let shadow = if wm.drop_shadow
        && !matches!(
            wm.style,
            WatermarkStyle::CinnabarSeal | WatermarkStyle::FilmDateStamp | WatermarkStyle::LiveCapsule
        ) {
        let sc = if is_light { [0, 0, 0, 110] } else { [255, 255, 255, 95] };
        Some((sc, (base_size * 0.045).max(1.0)))
    } else {
        None
    };

    match wm.style {
        // 1. 手机大厂 Shot on 旗舰标（含真实官方矢量 Logo）
        WatermarkStyle::ShotOnBrand => {
            let line1 = format!(
                "SHOT ON {}",
                if !photo.exif.model.is_empty() {
                    photo.exif.model.to_uppercase()
                } else {
                    main_text.to_uppercase()
                }
            );
            let line2 = if !sub_text.is_empty() {
                sub_text.to_string()
            } else if !specs.is_empty() {
                specs
            } else {
                photo.exif.lens.clone()
            };
            let f1 = (base_size * 0.30).max(10.0);
            let f2 = (base_size * 0.21).max(8.0);
            let r1 = FontRole::Primary(crate::model::FontTheme::ModernSans, true);
            let r2 = FontRole::Specs(crate::model::FontTheme::ModernSans);
            let w1 = measure_tracked(&line1, r1, f1, f1 * 0.07);
            let w2 = measure_tracked(&line2, r2, f2, f2 * 0.06);
            let text_w = w1.max(w2);

            let logo_h = (base_size * 0.56).round().max(12.0) as u32;
            let logo = rasterize_logo(
                settings.logo_id,
                photo.detected_logo,
                is_light,
                settings.logo_tone,
                logo_h,
                settings.custom_logo_path.as_deref(),
            );
            let (lw, lh) = logo
                .as_ref()
                .map(|(pm, _)| (pm.width() as f32, pm.height() as f32))
                .unwrap_or((0.0, 0.0));
            let gap = if lw > 0.0 { base_size * 0.26 } else { 0.0 };
            let total_w = (lw + gap + text_w + 16.0).ceil() as u32;
            let total_h = (lh.max(f1 + f2 * 1.7) + 12.0).ceil() as u32;

            let mut pm = Pixmap::new(total_w.max(4), total_h.max(4))?;
            let cy = total_h as f32 * 0.5;
            let mut cx: f32 = 8.0;

            if let Some((lpm, _)) = logo {
                pm.draw_pixmap(
                    cx.round() as i32,
                    (cy - lh * 0.5).round() as i32,
                    lpm.as_ref(),
                    &PixmapPaint::default(),
                    Transform::identity(),
                    None,
                );
                cx += lw;
                let dh = total_h as f32 * 0.58;
                fill_rect(&mut pm, cx + gap * 0.45, cy - dh * 0.5, (base_size * 0.022).max(1.2), dh, scol);
                cx += gap;
            }

            let y1 = if line2.is_empty() { cy } else { cy - f2 * 0.65 };
            draw_tracked_text(&mut pm, &line1, r1, f1, f1 * 0.07, cx, y1, TextAlign::Left, pcol, shadow);
            if !line2.is_empty() {
                draw_tracked_text(&mut pm, &line2, r2, f2, f2 * 0.06, cx, cy + f1 * 0.60, TextAlign::Left, scol, shadow);
            }
            Some(pm)
        }

        // 2. 华为 XMAGE / 旗舰硬件色标
        WatermarkStyle::XmageBadge => {
            let make_l = photo.exif.make.to_lowercase();
            let (badge_txt, badge_bg, badge_fg) = if make_l.contains("nikon") {
                ("NIKON Z", [234, 179, 8, 255], [17, 17, 17, 255])
            } else if make_l.contains("vivo") {
                ("ZEISS T*", [20, 30, 140, 255], [255, 255, 255, 255])
            } else {
                ("XMAGE", [200, 30, 43, 255], [255, 255, 255, 255])
            };
            let right_txt = if !photo.exif.model.is_empty() {
                if specs.is_empty() {
                    photo.exif.model.clone()
                } else {
                    format!("{}  ·  {}", photo.exif.model, specs)
                }
            } else {
                main_text.to_string()
            };

            let bf = (base_size * 0.24).max(9.0);
            let rf = (base_size * 0.24).max(9.0);
            let role_b = FontRole::Primary(crate::model::FontTheme::ModernSans, true);
            let role_r = FontRole::Specs(crate::model::FontTheme::ModernSans);
            let bw = measure_tracked(badge_txt, role_b, bf, bf * 0.12);
            let rw = measure_tracked(&right_txt, role_r, rf, rf * 0.05);
            let pill_w = bw + bf * 1.1;
            let pill_h = bf * 1.75;
            let gap = base_size * 0.2;
            let total_w = (pill_w + gap + rw + 16.0).ceil() as u32;
            let total_h = (pill_h + 12.0).ceil() as u32;

            let mut pm = Pixmap::new(total_w.max(4), total_h.max(4))?;
            let cy = total_h as f32 * 0.5;
            if let Some(path) = build_rounded_rect(8.0, cy - pill_h * 0.5, pill_w, pill_h, (pill_h * 0.18).max(3.0)) {
                let mut paint = Paint::default();
                let c = if wm.color_mode == WatermarkColorMode::Auto { badge_bg } else { pcol };
                paint.set_color(Color::from_rgba8(c[0], c[1], c[2], c[3]));
                paint.anti_alias = true;
                pm.fill_path(&path, &paint, FillRule::Winding, Transform::identity(), None);
            }
            let fg = if wm.color_mode == WatermarkColorMode::Auto {
                badge_fg
            } else if is_light {
                [17, 18, 22, 255]
            } else {
                [250, 250, 252, 255]
            };
            draw_tracked_text(&mut pm, badge_txt, role_b, bf, bf * 0.12, 8.0 + pill_w * 0.5, cy, TextAlign::Center, fg, None);
            draw_tracked_text(&mut pm, &right_txt, role_r, rf, rf * 0.05, 8.0 + pill_w + gap, cy, TextAlign::Left, pcol, shadow);
            Some(pm)
        }

        // 3. 哈苏 / 徕卡双行彩色竖条标
        WatermarkStyle::HasselbladBar => {
            let top = if !photo.exif.model.is_empty() {
                photo.exif.model.to_uppercase()
            } else {
                main_text.to_uppercase()
            };
            let bot = if !specs.is_empty() {
                specs.to_uppercase()
            } else {
                sub_text.to_uppercase()
            };
            let f1 = (base_size * 0.29).max(10.0);
            let f2 = (base_size * 0.19).max(8.0);
            let r1 = FontRole::Primary(crate::model::FontTheme::ModernSans, true);
            let r2 = FontRole::Mono;
            let w1 = measure_tracked(&top, r1, f1, f1 * 0.12);
            let w2 = measure_tracked(&bot, r2, f2, f2 * 0.10);
            let bar_w = (base_size * 0.065).max(3.0);
            let gap = base_size * 0.18;
            let total_w = (bar_w + gap + w1.max(w2) + 16.0).ceil() as u32;
            let total_h = (f1 + f2 * 1.7 + 12.0).ceil() as u32;

            let mut pm = Pixmap::new(total_w.max(4), total_h.max(4))?;
            let cy = total_h as f32 * 0.5;
            let make_l = photo.exif.make.to_lowercase();
            let bar_col = if make_l.contains("nikon") {
                [255, 225, 0, 255]
            } else if make_l.contains("vivo") {
                [59, 130, 246, 255]
            } else {
                [243, 111, 33, 255]
            };
            let bh = total_h as f32 * 0.72;
            fill_rect(&mut pm, 8.0, cy - bh * 0.5, bar_w, bh, bar_col);
            let tx = 8.0 + bar_w + gap;
            let y1 = if bot.is_empty() { cy } else { cy - f2 * 0.65 };
            draw_tracked_text(&mut pm, &top, r1, f1, f1 * 0.12, tx, y1, TextAlign::Left, pcol, shadow);
            if !bot.is_empty() {
                draw_tracked_text(&mut pm, &bot, r2, f2, f2 * 0.10, tx, cy + f1 * 0.60, TextAlign::Left, scol, shadow);
            }
            Some(pm)
        }

        // 4. 实况磨砂胶囊标
        WatermarkStyle::LiveCapsule => {
            let model = if !photo.exif.model.is_empty() {
                photo.exif.model.as_str()
            } else {
                main_text
            };
            let label = if specs.is_empty() {
                model.to_string()
            } else {
                format!("{}  |  {}", model, specs)
            };
            let f = (base_size * 0.24).max(9.0);
            let role = FontRole::Specs(crate::model::FontTheme::ModernSans);
            let tw = measure_tracked(&label, role, f, f * 0.04);
            let logo_h = (f * 1.45).round().max(10.0) as u32;
            let logo = rasterize_logo(
                settings.logo_id,
                photo.detected_logo,
                true,
                settings.logo_tone,
                logo_h,
                settings.custom_logo_path.as_deref(),
            );
            let (lw, lh) = logo
                .as_ref()
                .map(|(pm, _)| (pm.width() as f32, pm.height() as f32))
                .unwrap_or((0.0, 0.0));
            let gap = if lw > 0.0 { f * 0.65 } else { 0.0 };
            let pad_x = f * 1.0;
            let pill_h = lh.max(f) * 1.85;
            let pill_w = pad_x * 2.0 + lw + gap + tw;
            let total_w = (pill_w + 8.0).ceil() as u32;
            let total_h = (pill_h + 8.0).ceil() as u32;

            let mut pm = Pixmap::new(total_w.max(4), total_h.max(4))?;
            if let Some(path) = build_rounded_rect(4.0, 4.0, pill_w, pill_h, pill_h * 0.5) {
                let mut fill = Paint::default();
                fill.set_color(Color::from_rgba8(14, 16, 22, 155));
                fill.anti_alias = true;
                pm.fill_path(&path, &fill, FillRule::Winding, Transform::identity(), None);

                let mut st = Paint::default();
                st.set_color(Color::from_rgba8(255, 255, 255, 68));
                st.anti_alias = true;
                let stroke = Stroke { width: (base_size * 0.018).max(1.0), ..Stroke::default() };
                pm.stroke_path(&path, &st, &stroke, Transform::identity(), None);
            }
            let cy = total_h as f32 * 0.5;
            let mut cx = 4.0 + pad_x;
            if let Some((lpm, _)) = logo {
                pm.draw_pixmap(
                    cx.round() as i32,
                    (cy - lh * 0.5).round() as i32,
                    lpm.as_ref(),
                    &PixmapPaint::default(),
                    Transform::identity(),
                    None,
                );
                cx += lw + gap;
            }
            draw_tracked_text(&mut pm, &label, role, f, f * 0.04, cx, cy, TextAlign::Left, [248, 250, 252, 255], None);
            Some(pm)
        }

        // 5. 500px / 图虫摄影师版权标
        WatermarkStyle::Gallery500px => {
            let author = if main_text.starts_with('©') {
                main_text.to_string()
            } else {
                format!("© {}", main_text)
            };
            let plat = if sub_text.is_empty() {
                "500px · TUCHONG".to_string()
            } else {
                sub_text.to_uppercase()
            };
            let f1 = (base_size * 0.28).max(10.0);
            let f2 = (base_size * 0.18).max(8.0);
            let r1 = FontRole::Primary(crate::model::FontTheme::ModernSans, true);
            let r2 = FontRole::Specs(crate::model::FontTheme::ModernSans);
            let w1 = measure_tracked(&author, r1, f1, f1 * 0.06);
            let w2 = measure_tracked(&plat, r2, f2, f2 * 0.12);
            let icon_d = base_size * 0.48;
            let gap = base_size * 0.18;
            let total_w = (icon_d + gap + w1.max(w2) + 16.0).ceil() as u32;
            let total_h = (icon_d.max(f1 + f2 * 1.6) + 12.0).ceil() as u32;

            let mut pm = Pixmap::new(total_w.max(4), total_h.max(4))?;
            let cy = total_h as f32 * 0.5;
            let icx = 8.0 + icon_d * 0.5;
            let r = icon_d * 0.5;
            stroke_circle(&mut pm, icx, cy, r * 0.9, (icon_d * 0.065).max(1.4), pcol);
            stroke_circle(&mut pm, icx, cy, r * 0.34, (icon_d * 0.06).max(1.2), pcol);

            let tx = 8.0 + icon_d + gap;
            draw_tracked_text(&mut pm, &author, r1, f1, f1 * 0.06, tx, cy - f2 * 0.62, TextAlign::Left, pcol, shadow);
            draw_tracked_text(&mut pm, &plat, r2, f2, f2 * 0.12, tx, cy + f1 * 0.58, TextAlign::Left, scol, shadow);
            Some(pm)
        }

        // 6. 视觉中国 / 商用图库版权防盗框
        WatermarkStyle::StockVcg => {
            let title = format!("© {}", main_text.trim_start_matches('©').trim().to_uppercase());
            let digits: String = photo.exif.date_taken.chars().filter(|c| c.is_ascii_digit()).collect();
            let id_str = if !sub_text.is_empty() {
                sub_text.to_uppercase()
            } else {
                format!("VISUAL ARCHIVE · ID {}", if digits.is_empty() { "20261214" } else { &digits })
            };
            let f1 = (base_size * 0.33).max(11.0);
            let f2 = (base_size * 0.18).max(8.0);
            let r1 = FontRole::Primary(crate::model::FontTheme::ModernSans, true);
            let r2 = FontRole::Mono;
            let w1 = measure_tracked(&title, r1, f1, f1 * 0.12);
            let w2 = measure_tracked(&id_str, r2, f2, f2 * 0.09);
            let box_w = w1.max(w2) + base_size * 0.65;
            let box_h = f1 + f2 * 1.9 + base_size * 0.32;
            let total_w = (box_w * 1.35 + 16.0).ceil() as u32;
            let total_h = (box_h * 1.55 + 16.0).ceil() as u32;

            let mut pm = Pixmap::new(total_w.max(4), total_h.max(4))?;
            let cx = total_w as f32 * 0.5;
            let cy = total_h as f32 * 0.5;

            // 保护性斜向细线
            let mut pb = PathBuilder::new();
            pb.move_to(6.0, 6.0);
            pb.line_to(total_w as f32 - 6.0, total_h as f32 - 6.0);
            pb.move_to(6.0, total_h as f32 - 6.0);
            pb.line_to(total_w as f32 - 6.0, 6.0);
            if let Some(path) = pb.finish() {
                let mut lp = Paint::default();
                lp.set_color(Color::from_rgba8(sec[0], sec[1], sec[2], 85));
                lp.anti_alias = true;
                let st = Stroke { width: (base_size * 0.016).max(1.0), ..Stroke::default() };
                pm.stroke_path(&path, &lp, &st, Transform::identity(), None);
            }

            if let Some(rect) = Rect::from_xywh(cx - box_w * 0.5, cy - box_h * 0.5, box_w, box_h) {
                let path = PathBuilder::from_rect(rect);
                let mut bp = Paint::default();
                bp.set_color(Color::from_rgba8(prim[0], prim[1], prim[2], 220));
                bp.anti_alias = true;
                let st = Stroke { width: (base_size * 0.022).max(1.2), ..Stroke::default() };
                pm.stroke_path(&path, &bp, &st, Transform::identity(), None);
            }
            draw_tracked_text(&mut pm, &title, r1, f1, f1 * 0.12, cx, cy - f2 * 0.65, TextAlign::Center, pcol, shadow);
            draw_tracked_text(&mut pm, &id_str, r2, f2, f2 * 0.09, cx, cy + f1 * 0.60, TextAlign::Center, scol, shadow);
            Some(pm)
        }

        // 7. 国家地理经典黄框角标
        WatermarkStyle::NatGeoBadge => {
            let ph = base_size * 0.62;
            let pw = ph * 0.70;
            let sw = (pw * 0.16).max(3.0);
            let l1 = main_text.to_uppercase();
            let l2 = if !sub_text.is_empty() {
                sub_text.to_uppercase()
            } else if !photo.exif.date_taken.is_empty() {
                photo.exif.date_taken.clone()
            } else {
                "DOCUMENTARY".to_string()
            };
            let f1 = (base_size * 0.27).max(10.0);
            let f2 = (base_size * 0.17).max(8.0);
            let r1 = FontRole::Primary(crate::model::FontTheme::ModernSans, true);
            let r2 = FontRole::Specs(crate::model::FontTheme::ModernSans);
            let w1 = measure_tracked(&l1, r1, f1, f1 * 0.11);
            let w2 = measure_tracked(&l2, r2, f2, f2 * 0.12);
            let gap = base_size * 0.22;
            let total_w = (pw + gap + w1.max(w2) + 16.0).ceil() as u32;
            let total_h = (ph.max(f1 + f2 * 1.6) + 12.0).ceil() as u32;

            let mut pm = Pixmap::new(total_w.max(4), total_h.max(4))?;
            let cy = total_h as f32 * 0.5;
            if let Some(rect) = Rect::from_xywh(8.0 + sw * 0.5, cy - ph * 0.5 + sw * 0.5, pw - sw, ph - sw) {
                let path = PathBuilder::from_rect(rect);
                let mut yp = Paint::default();
                let yc = if wm.color_mode == WatermarkColorMode::Auto { [255, 204, 0, 255] } else { pcol };
                yp.set_color(Color::from_rgba8(yc[0], yc[1], yc[2], yc[3]));
                yp.anti_alias = true;
                let st = Stroke { width: sw, ..Stroke::default() };
                pm.stroke_path(&path, &yp, &st, Transform::identity(), None);
            }
            let tx = 8.0 + pw + gap;
            draw_tracked_text(&mut pm, &l1, r1, f1, f1 * 0.11, tx, cy - f2 * 0.62, TextAlign::Left, pcol, shadow);
            draw_tracked_text(&mut pm, &l2, r2, f2, f2 * 0.12, tx, cy + f1 * 0.58, TextAlign::Left, scol, shadow);
            Some(pm)
        }

        // 8. 马格南纪实档案标
        WatermarkStyle::MagnumCredit => {
            let suffix = if !sub_text.is_empty() {
                sub_text.to_uppercase()
            } else if !photo.exif.date_taken.is_empty() {
                photo.exif.date_taken.clone()
            } else {
                "ARCHIVE 2026".to_string()
            };
            let credit = format!(
                "[ 36A ]  © {} / {}",
                main_text.trim_start_matches('©').trim().to_uppercase(),
                suffix
            );
            let f = (base_size * 0.22).max(9.0);
            let tw = measure_tracked(&credit, FontRole::Mono, f, f * 0.13);
            let total_w = (tw + 20.0).ceil() as u32;
            let total_h = (f * 2.2 + 8.0).ceil() as u32;

            let mut pm = Pixmap::new(total_w.max(4), total_h.max(4))?;
            let cx = total_w as f32 * 0.5;
            let cy = total_h as f32 * 0.45;
            draw_tracked_text(&mut pm, &credit, FontRole::Mono, f, f * 0.13, cx, cy, TextAlign::Center, pcol, shadow);
            fill_rect(&mut pm, cx - tw * 0.5, cy + f * 0.78, tw, (f * 0.06).max(1.0), scol);
            Some(pm)
        }

        // 9. 手写花体签名（中英文自动适配毛笔楷/斜体花体）
        WatermarkStyle::Calligraphy => {
            let is_cjk = has_cjk(main_text);
            let f1 = (base_size * if is_cjk { 0.94 } else { 1.05 }).max(16.0);
            let f2 = (base_size * 0.20).max(8.0);
            let r1 = if is_cjk { FontRole::CalligraphyCjk } else { FontRole::CalligraphyLatin };
            let r2 = FontRole::Specs(crate::model::FontTheme::ModernSans);
            let w1 = measure_tracked(main_text, r1, f1, f1 * 0.04);
            let w2 = measure_tracked(sub_text, r2, f2, f2 * 0.20);
            let total_w = (w1.max(w2) + f1 * 0.45).ceil() as u32;
            let total_h = (f1 * 1.25 + if sub_text.is_empty() { 10.0 } else { f2 * 2.2 }).ceil() as u32;

            let mut pm = Pixmap::new(total_w.max(4), total_h.max(4))?;
            let cx = total_w as f32 * 0.5;
            let cy = total_h as f32 * 0.5;
            let y1 = if sub_text.is_empty() { cy } else { cy - f2 * 0.8 };
            draw_tracked_text(&mut pm, main_text, r1, f1, f1 * 0.04, cx, y1, TextAlign::Center, pcol, shadow);
            if !sub_text.is_empty() {
                draw_tracked_text(&mut pm, sub_text, r2, f2, f2 * 0.20, cx, cy + f1 * 0.44, TextAlign::Center, scol, shadow);
            }
            Some(pm)
        }

        // 10. 中式朱砂闲章（支持 1-4 字传统右上->右下->左上->左下读序 + 阴文/阳文）
        WatermarkStyle::CinnabarSeal => {
            let chars: Vec<char> = main_text.chars().filter(|c| !c.is_whitespace()).take(4).collect();
            let cnt = chars.len().max(1);
            let bw = (base_size * if cnt <= 2 { 0.64 } else { 1.06 }).round().max(24.0);
            let bh = (base_size * if cnt == 1 { 0.64 } else { 1.06 }).round().max(24.0);
            let total_w = (bw + 8.0).ceil() as u32;
            let total_h = (bh + 8.0).ceil() as u32;
            let mut pm = Pixmap::new(total_w, total_h)?;

            let seal_red = if wm.color_mode == WatermarkColorMode::Auto {
                [186, 50, 42, 255]
            } else {
                pcol
            };
            let radius = (bw * 0.08).max(3.0);
            let (ox, oy) = (4.0, 4.0);

            if let Some(path) = build_rounded_rect(ox, oy, bw, bh, radius) {
                let mut paint = Paint::default();
                paint.set_color(Color::from_rgba8(seal_red[0], seal_red[1], seal_red[2], seal_red[3]));
                paint.anti_alias = true;
                if wm.seal_filled {
                    pm.fill_path(&path, &paint, FillRule::Winding, Transform::identity(), None);
                    // 细微内刻框线
                    let ins = (bw * 0.065).max(2.0);
                    if let Some(ip) = build_rounded_rect(ox + ins, oy + ins, bw - ins * 2.0, bh - ins * 2.0, radius * 0.5) {
                        let mut ipaint = Paint::default();
                        ipaint.set_color(Color::from_rgba8(255, 248, 238, 108));
                        ipaint.anti_alias = true;
                        let st = Stroke { width: (bw * 0.022).max(1.0), ..Stroke::default() };
                        pm.stroke_path(&ip, &ipaint, &st, Transform::identity(), None);
                    }
                } else {
                    let st = Stroke { width: (bw * 0.055).max(2.0), ..Stroke::default() };
                    pm.stroke_path(&path, &paint, &st, Transform::identity(), None);
                }
            }

            let fg = if wm.seal_filled { [250, 245, 236, 255] } else { seal_red };
            let cx = ox + bw * 0.5;
            let cy = oy + bh * 0.5;
            if chars.len() <= 1 {
                let ch = chars.first().copied().unwrap_or('印').to_string();
                draw_tracked_text(&mut pm, &ch, FontRole::SealSerif, bw * 0.56, 0.0, cx, cy, TextAlign::Center, fg, None);
            } else if chars.len() == 2 {
                let s0 = chars[0].to_string();
                let s1 = chars[1].to_string();
                draw_tracked_text(&mut pm, &s0, FontRole::SealSerif, bw * 0.50, 0.0, cx, cy - bh * 0.21, TextAlign::Center, fg, None);
                draw_tracked_text(&mut pm, &s1, FontRole::SealSerif, bw * 0.50, 0.0, cx, cy + bh * 0.22, TextAlign::Center, fg, None);
            } else {
                let sz = bw * 0.36;
                let coords = [
                    (cx + bw * 0.20, cy - bh * 0.20),
                    (cx + bw * 0.20, cy + bh * 0.21),
                    (cx - bw * 0.20, cy - bh * 0.20),
                    (cx - bw * 0.20, cy + bh * 0.21),
                ];
                for (i, ch) in chars.iter().enumerate() {
                    let s = ch.to_string();
                    draw_tracked_text(&mut pm, &s, FontRole::SealSerif, sz, 0.0, coords[i].0, coords[i].1, TextAlign::Center, fg, None);
                }
            }
            Some(pm)
        }

        // 11. 东方竖排题款 + 迷你朱砂印
        WatermarkStyle::VerticalPoem => {
            let chars: Vec<char> = main_text.chars().filter(|c| !c.is_whitespace()).take(12).collect();
            let cs = (base_size * 0.44).max(14.0);
            let step = cs * 1.22;
            let mini_seal = cs * 0.62;
            let total_h = (chars.len() as f32 * step + mini_seal * 1.7 + 16.0).ceil() as u32;
            let total_w = (cs * 1.6 + 12.0).ceil() as u32;
            let mut pm = Pixmap::new(total_w.max(8), total_h.max(8))?;
            let cx = total_w as f32 * 0.5;
            let role = if has_cjk(main_text) { FontRole::SealSerif } else { FontRole::Primary(crate::model::FontTheme::GallerySerif, false) };

            let mut cy = 8.0 + cs * 0.6;
            for ch in &chars {
                let s = ch.to_string();
                draw_tracked_text(&mut pm, &s, role, cs, 0.0, cx, cy, TextAlign::Center, pcol, shadow);
                cy += step;
            }
            let sy = cy + mini_seal * 0.25;
            if let Some(path) = build_rounded_rect(cx - mini_seal * 0.5, sy - mini_seal * 0.5, mini_seal, mini_seal, (mini_seal * 0.16).max(2.0)) {
                let mut sp = Paint::default();
                sp.set_color(Color::from_rgba8(186, 50, 42, 255));
                sp.anti_alias = true;
                pm.fill_path(&path, &sp, FillRule::Winding, Transform::identity(), None);
            }
            let glyph = sub_text.chars().next().unwrap_or('印').to_string();
            draw_tracked_text(&mut pm, &glyph, FontRole::SealSerif, mini_seal * 0.58, 0.0, cx, sy, TextAlign::Center, [250, 245, 236, 255], None);
            Some(pm)
        }

        // 12. 圆形摄影印戳
        WatermarkStyle::StudioStamp => {
            let diam = (base_size * 1.55).round().max(48.0);
            let total = (diam + 12.0).ceil() as u32;
            let mut pm = Pixmap::new(total, total)?;
            let cx = total as f32 * 0.5;
            let cy = total as f32 * 0.5;
            let ro = diam * 0.5;
            let ri = ro * 0.72;

            stroke_circle(&mut pm, cx, cy, ro, (diam * 0.018).max(1.4), pcol);
            stroke_circle(&mut pm, cx, cy, ri, (diam * 0.009).max(1.0), scol);

            let top = main_text.to_uppercase();
            let bot = if sub_text.is_empty() { "ARCHIVE 2026".to_string() } else { sub_text.to_uppercase() };
            let tf = (diam * 0.105).max(8.0);
            let role_s = FontRole::Primary(crate::model::FontTheme::ModernSans, true);
            draw_tracked_text(&mut pm, &top.chars().take(12).collect::<String>(), role_s, tf, tf * 0.14, cx, cy - ri * 0.45, TextAlign::Center, pcol, None);
            draw_tracked_text(&mut pm, &bot.chars().take(14).collect::<String>(), role_s, tf * 0.85, tf * 0.12, cx, cy + ri * 0.48, TextAlign::Center, scol, None);

            let initials: String = main_text
                .chars()
                .filter(|c| c.is_alphanumeric() || ('\u{4E00}'..='\u{9FFF}').contains(c))
                .take(2)
                .collect::<String>()
                .to_uppercase();
            let center_s = if initials.is_empty() { "FC".to_string() } else { initials };
            draw_tracked_text(
                &mut pm,
                &center_s,
                FontRole::Primary(crate::model::FontTheme::GallerySerif, false),
                diam * 0.24,
                0.0,
                cx,
                cy,
                TextAlign::Center,
                pcol,
                None,
            );
            Some(pm)
        }

        // 13. 胶片日期红戳
        WatermarkStyle::FilmDateStamp => {
            let date_str = film_date_text(photo, &wm.text);
            let f = (base_size * 0.44).max(14.0);
            let tw = measure_tracked(&date_str, FontRole::Mono, f, f * 0.12);
            let total_w = (tw + f * 0.6).ceil() as u32;
            let total_h = (f * 1.6).ceil() as u32;
            let mut pm = Pixmap::new(total_w.max(8), total_h.max(8))?;
            let cx = total_w as f32 * 0.5;
            let cy = total_h as f32 * 0.5;
            let glow = if wm.color_mode == WatermarkColorMode::Auto { [255, 88, 41, 140] } else { [prim[0], prim[1], prim[2], 130] };
            let core = if wm.color_mode == WatermarkColorMode::Auto { [255, 168, 112, 255] } else { pcol };
            for (dx, dy) in [(-1.5, 0.0), (1.5, 0.0), (0.0, -1.5), (0.0, 1.5)] {
                draw_tracked_text(&mut pm, &date_str, FontRole::Mono, f, f * 0.12, cx + dx, cy + dy, TextAlign::Center, glow, None);
            }
            draw_tracked_text(&mut pm, &date_str, FontRole::Mono, f, f * 0.12, cx, cy, TextAlign::Center, core, None);
            Some(pm)
        }

        // 14. 极简画册角标
        WatermarkStyle::MinimalMark => {
            let d1 = main_text.to_uppercase();
            let d2 = sub_text.to_uppercase();
            let f1 = (base_size * 0.30).max(10.0);
            let f2 = (base_size * 0.19).max(8.0);
            let r1 = FontRole::Primary(crate::model::FontTheme::ModernSans, true);
            let r2 = FontRole::Specs(crate::model::FontTheme::ModernSans);
            let w1 = measure_tracked(&d1, r1, f1, f1 * 0.20);
            let w2 = measure_tracked(&d2, r2, f2, f2 * 0.22);
            let rule_w = base_size * 0.36;
            let gap = base_size * 0.14;
            let total_w = ((rule_w + gap + w1).max(w2) + 16.0).ceil() as u32;
            let total_h = (f1 * 1.4 + if d2.is_empty() { 10.0 } else { f2 * 1.9 }).ceil() as u32;

            let mut pm = Pixmap::new(total_w.max(4), total_h.max(4))?;
            let cy = total_h as f32 * 0.5;
            let y1 = if d2.is_empty() { cy } else { cy - f2 * 0.7 };
            fill_rect(&mut pm, 8.0, y1 - 0.7, rule_w, (f1 * 0.08).max(1.2), scol);
            draw_tracked_text(&mut pm, &d1, r1, f1, f1 * 0.20, 8.0 + rule_w + gap, y1, TextAlign::Left, pcol, shadow);
            if !d2.is_empty() {
                draw_tracked_text(&mut pm, &d2, r2, f2, f2 * 0.22, 8.0, cy + f1 * 0.65, TextAlign::Left, scol, shadow);
            }
            Some(pm)
        }

        // 15. 自定义透明签名图
        WatermarkStyle::CustomImage => {
            let path = wm.custom_image_path.as_deref()?;
            let img = image::open(path).ok()?.to_rgba8();
            let (iw, ih) = img.dimensions();
            let ratio = iw as f32 / ih.max(1) as f32;
            let dh = (base_size * 1.2).round().max(16.0) as u32;
            let dw = ((dh as f32 * ratio).round() as u32).max(16);
            let resized = crate::wechat::resize_lanczos3(&img, dw, dh);
            let mut pm = Pixmap::new(dw, dh)?;
            let dst = pm.data_mut();
            for (i, px) in resized.pixels().enumerate() {
                let a = px[3] as f32 / 255.0;
                dst[i * 4] = (px[0] as f32 * a) as u8;
                dst[i * 4 + 1] = (px[1] as f32 * a) as u8;
                dst[i * 4 + 2] = (px[2] as f32 * a) as u8;
                dst[i * 4 + 3] = px[3];
            }
            Some(pm)
        }
    }
}

/// 在照片区域内绘制艺术水印
pub fn render_watermark(
    canvas: &mut Pixmap,
    layout: &ComputedLayout,
    photo_img: &RgbaImage,
    photo: &PhotoItem,
    settings: &FrameSettings,
) {
    let wm = &settings.watermark;
    if !wm.enabled {
        return;
    }

    let short_edge = layout.photo_w.min(layout.photo_h);
    let base_size = (short_edge * 0.068 * wm.scale).max(20.0);
    let local_lum = sample_local_lum(photo_img, wm.pos);
    let (prim, sec, is_light) = resolve_wm_colors(wm, local_lum);

    let eff_base = if wm.pos == WatermarkPos::Tiled {
        base_size * 0.82
    } else {
        base_size
    };
    let Some(stamp) = build_stamp_pixmap(wm, settings, photo, eff_base, prim, sec, is_light) else {
        return;
    };

    // 严格裁切在照片区域内（遵守照片圆角）
    let mut mask = tiny_skia::Mask::new(canvas.width(), canvas.height());
    if let Some(ref mut m) = mask {
        if let Some(clip_path) = build_rounded_rect(
            layout.photo_x,
            layout.photo_y,
            layout.photo_w,
            layout.photo_h,
            layout.photo_radius_px,
        ) {
            m.fill_path(&clip_path, FillRule::Winding, true, Transform::identity());
        }
    }

    let sw = stamp.width() as f32;
    let sh = stamp.height() as f32;

    if wm.pos == WatermarkPos::Tiled {
        let paint = PixmapPaint {
            opacity: (wm.opacity * 0.42).clamp(0.05, 0.45),
            quality: FilterQuality::Bilinear,
            ..PixmapPaint::default()
        };
        let step_x = (sw * 1.9).max(150.0);
        let step_y = (sh * 2.5).max(120.0);
        let rot = if wm.rotation.abs() < 0.5 { -22.0 } else { wm.rotation };
        let cols = (layout.photo_w / step_x).ceil() as i32 + 2;
        let rows = (layout.photo_h / step_y).ceil() as i32 + 2;

        for r in -1..rows {
            for c in -1..cols {
                let cx = layout.photo_x + c as f32 * step_x + if r % 2 == 0 { 0.0 } else { step_x * 0.5 };
                let cy = layout.photo_y + r as f32 * step_y;
                let xf = Transform::from_translate(-sw * 0.5, -sh * 0.5)
                    .post_rotate(rot)
                    .post_translate(cx, cy);
                canvas.draw_pixmap(0, 0, stamp.as_ref(), &paint, xf, mask.as_ref());
            }
        }
    } else {
        let pad = (short_edge * wm.margin).round();
        let (cx, cy) = match wm.pos {
            WatermarkPos::TopLeft => (layout.photo_x + pad + sw * 0.5, layout.photo_y + pad + sh * 0.5),
            WatermarkPos::TopRight => (layout.photo_x + layout.photo_w - pad - sw * 0.5, layout.photo_y + pad + sh * 0.5),
            WatermarkPos::BottomLeft => (layout.photo_x + pad + sw * 0.5, layout.photo_y + layout.photo_h - pad - sh * 0.5),
            WatermarkPos::BottomCenter => (layout.photo_x + layout.photo_w * 0.5, layout.photo_y + layout.photo_h - pad - sh * 0.5),
            WatermarkPos::Center => (layout.photo_x + layout.photo_w * 0.5, layout.photo_y + layout.photo_h * 0.5),
            WatermarkPos::BottomRight | WatermarkPos::Tiled => (
                layout.photo_x + layout.photo_w - pad - sw * 0.5,
                layout.photo_y + layout.photo_h - pad - sh * 0.5,
            ),
        };
        let paint = PixmapPaint {
            opacity: wm.opacity.clamp(0.05, 1.0),
            quality: FilterQuality::Bilinear,
            ..PixmapPaint::default()
        };
        let xf = Transform::from_translate(-sw * 0.5, -sh * 0.5)
            .post_rotate(wm.rotation)
            .post_translate(cx, cy);
        canvas.draw_pixmap(0, 0, stamp.as_ref(), &paint, xf, mask.as_ref());
    }
}
