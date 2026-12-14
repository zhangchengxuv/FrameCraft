use crate::analyzer::format_ratio_label;
use crate::exif_reader::format_date_str;
use crate::font_engine::{
    draw_rotated_90_text, draw_tracked_text, fit_font_size, measure_tracked, FontRole, TextAlign,
};
use crate::layout::{compute_layout, resolve_colors, ComputedLayout, ResolvedColors};
use crate::logos::rasterize_logo;
use crate::model::{
    Composition, DecorationStyle, FrameSettings, FrameStyle, PhotoItem, SeparatorStyle,
};
use crate::watermark::render_watermark;
use crate::wechat::resize_lanczos3;
use image::RgbaImage;
use tiny_skia::{
    Color, FillRule, FilterQuality, GradientStop, LinearGradient, Mask, Paint, PathBuilder, Pixmap,
    PixmapPaint, Point, Rect, SpreadMode, Stroke, Transform,
};

pub struct RenderOutput {
    pub image: RgbaImage,
    pub layout: ComputedLayout,
}

fn sep_str(s: SeparatorStyle) -> &'static str {
    match s {
        SeparatorStyle::Dot => "  ·  ",
        SeparatorStyle::Pipe => "  |  ",
        SeparatorStyle::Slash => "  /  ",
        SeparatorStyle::Space => "    ",
    }
}

struct FooterText {
    camera: String,
    lens: String,
    specs: String,
    date: String,
    title: String,
    subtitle: String,
}

fn build_footer_text(photo: &PhotoItem, s: &FrameSettings) -> FooterText {
    let f = &s.fields;
    let focal = if f.focal_length {
        if f.prefer_35mm && !photo.exif.focal_length_35mm.is_empty() {
            photo.exif.focal_length_35mm.as_str()
        } else if !photo.exif.focal_length.is_empty() {
            photo.exif.focal_length.as_str()
        } else {
            photo.exif.focal_length_35mm.as_str()
        }
    } else {
        ""
    };

    let mut parts = Vec::new();
    if !focal.is_empty() {
        parts.push(focal);
    }
    if f.aperture && !photo.exif.aperture.is_empty() {
        parts.push(photo.exif.aperture.as_str());
    }
    if f.shutter_speed && !photo.exif.shutter_speed.is_empty() {
        parts.push(photo.exif.shutter_speed.as_str());
    }
    if f.iso && !photo.exif.iso.is_empty() {
        parts.push(photo.exif.iso.as_str());
    }
    if f.exposure_bias && !photo.exif.exposure_bias.is_empty() {
        parts.push(photo.exif.exposure_bias.as_str());
    }
    let mut specs = parts.join(sep_str(s.separator));
    if s.uppercase_specs {
        specs = specs.to_uppercase();
    }

    FooterText {
        camera: if f.camera { photo.exif.model.trim().to_string() } else { String::new() },
        lens: if f.lens { photo.exif.lens.trim().to_string() } else { String::new() },
        specs,
        date: if f.date_taken {
            format_date_str(photo.exif.date_iso.as_deref(), photo.exif.date_taken.trim(), s.date_format)
        } else {
            String::new()
        },
        title: if f.custom_title { photo.exif.custom_title.trim().to_string() } else { String::new() },
        subtitle: if f.custom_subtitle { photo.exif.custom_subtitle.trim().to_string() } else { String::new() },
    }
}

fn rgba_to_pixmap(img: &RgbaImage) -> Option<Pixmap> {
    let (w, h) = img.dimensions();
    let mut pm = Pixmap::new(w, h)?;
    let dst = pm.data_mut();
    for (i, px) in img.pixels().enumerate() {
        let a = px[3];
        if a == 255 {
            dst[i * 4] = px[0];
            dst[i * 4 + 1] = px[1];
            dst[i * 4 + 2] = px[2];
            dst[i * 4 + 3] = 255;
        } else {
            let af = a as f32 / 255.0;
            dst[i * 4] = (px[0] as f32 * af) as u8;
            dst[i * 4 + 1] = (px[1] as f32 * af) as u8;
            dst[i * 4 + 2] = (px[2] as f32 * af) as u8;
            dst[i * 4 + 3] = a;
        }
    }
    Some(pm)
}

fn pixmap_to_rgba(pm: &Pixmap) -> RgbaImage {
    let w = pm.width();
    let h = pm.height();
    let mut out = vec![0u8; (w * h * 4) as usize];
    for (i, ch) in pm.data().chunks_exact(4).enumerate() {
        let a = ch[3];
        if a == 255 {
            out[i * 4] = ch[0];
            out[i * 4 + 1] = ch[1];
            out[i * 4 + 2] = ch[2];
            out[i * 4 + 3] = 255;
        } else if a > 0 {
            let af = a as f32 / 255.0;
            out[i * 4] = (ch[0] as f32 / af).min(255.0) as u8;
            out[i * 4 + 1] = (ch[1] as f32 / af).min(255.0) as u8;
            out[i * 4 + 2] = (ch[2] as f32 / af).min(255.0) as u8;
            out[i * 4 + 3] = a;
        }
    }
    RgbaImage::from_raw(w, h, out).unwrap_or_else(|| RgbaImage::new(w, h))
}

fn rounded_rect(x: f32, y: f32, w: f32, h: f32, r: f32) -> Option<tiny_skia::Path> {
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

fn fill_solid(pm: &mut Pixmap, x: f32, y: f32, w: f32, h: f32, c: [u8; 4]) {
    let Some(rect) = Rect::from_xywh(x, y, w, h) else {
        return;
    };
    let mut p = Paint::default();
    p.set_color(Color::from_rgba8(c[0], c[1], c[2], c[3]));
    pm.fill_rect(rect, &p, Transform::identity(), None);
}

fn stroke_rect(pm: &mut Pixmap, x: f32, y: f32, w: f32, h: f32, r: f32, sw: f32, c: [u8; 4]) {
    let Some(path) = rounded_rect(x, y, w, h, r) else {
        return;
    };
    let mut p = Paint::default();
    p.set_color(Color::from_rgba8(c[0], c[1], c[2], c[3]));
    p.anti_alias = true;
    let st = Stroke { width: sw, ..Stroke::default() };
    pm.stroke_path(&path, &p, &st, Transform::identity(), None);
}

/// 快速缩图高斯模糊（在 140px 小图上做盒式模糊再放大，速度 <3ms 且柔滑无断层）
fn make_blurred_backdrop(src: &RgbaImage, cw: u32, ch: u32, blur_pct: f32, brightness: f32) -> Option<Pixmap> {
    let bw = 140u32;
    let bh = ((ch as f32 / cw.max(1) as f32) * bw as f32).round().max(48.0) as u32;
    let mut small = resize_lanczos3(src, bw, bh);

    let radius = ((blur_pct / 100.0) * 14.0).round().clamp(3.0, 16.0) as i32;
    // 2 次分离盒式模糊近似高斯散景
    for _ in 0..2 {
        let tmp = small.clone();
        // 水平模糊
        for y in 0..bh {
            for x in 0..bw {
                let mut acc = [0u32; 3];
                let mut cnt = 0u32;
                let x0 = (x as i32 - radius).max(0) as u32;
                let x1 = (x as i32 + radius).min(bw as i32 - 1) as u32;
                for sx in x0..=x1 {
                    let px = tmp.get_pixel(sx, y);
                    acc[0] += px[0] as u32;
                    acc[1] += px[1] as u32;
                    acc[2] += px[2] as u32;
                    cnt += 1;
                }
                small.put_pixel(x, y, image::Rgba([(acc[0] / cnt) as u8, (acc[1] / cnt) as u8, (acc[2] / cnt) as u8, 255]));
            }
        }
        let tmp2 = small.clone();
        // 垂直模糊
        for y in 0..bh {
            for x in 0..bw {
                let mut acc = [0u32; 3];
                let mut cnt = 0u32;
                let y0 = (y as i32 - radius).max(0) as u32;
                let y1 = (y as i32 + radius).min(bh as i32 - 1) as u32;
                for sy in y0..=y1 {
                    let px = tmp2.get_pixel(x, sy);
                    acc[0] += px[0] as u32;
                    acc[1] += px[1] as u32;
                    acc[2] += px[2] as u32;
                    cnt += 1;
                }
                small.put_pixel(x, y, image::Rgba([(acc[0] / cnt) as u8, (acc[1] / cnt) as u8, (acc[2] / cnt) as u8, 255]));
            }
        }
    }

    // 亮度与微饱和度调整
    for px in small.pixels_mut() {
        let r = px[0] as f32;
        let g = px[1] as f32;
        let b = px[2] as f32;
        let lum = 0.2126 * r + 0.7152 * g + 0.0722 * b;
        let sat = 1.18;
        px[0] = ((lum + (r - lum) * sat) * brightness).clamp(0.0, 255.0) as u8;
        px[1] = ((lum + (g - lum) * sat) * brightness).clamp(0.0, 255.0) as u8;
        px[2] = ((lum + (b - lum) * sat) * brightness).clamp(0.0, 255.0) as u8;
    }

    let small_pm = rgba_to_pixmap(&small)?;
    let mut dst = Pixmap::new(cw, ch)?;
    let sx = cw as f32 / bw as f32;
    let sy = ch as f32 / bh as f32;
    dst.draw_pixmap(
        0,
        0,
        small_pm.as_ref(),
        &PixmapPaint { quality: FilterQuality::Bilinear, ..PixmapPaint::default() },
        Transform::from_scale(sx, sy),
        None,
    );
    Some(dst)
}

/// 轻柔多层扩散柔影
fn draw_soft_shadow(pm: &mut Pixmap, x: f32, y: f32, w: f32, h: f32, r: f32, spread: f32, strength: f32) {
    let layers = 6;
    for i in (1..=layers).rev() {
        let t = i as f32 / layers as f32;
        let expand = spread * t;
        let offset_y = spread * 0.35 * t;
        let alpha = ((1.0 - t * 0.75) * 44.0 * strength).clamp(1.0, 60.0) as u8;
        if let Some(path) = rounded_rect(x - expand, y - expand * 0.6 + offset_y, w + expand * 2.0, h + expand * 1.6, r + expand * 0.5) {
            let mut p = Paint::default();
            p.set_color(Color::from_rgba8(0, 0, 0, alpha));
            p.anti_alias = true;
            pm.fill_path(&path, &p, FillRule::Winding, Transform::identity(), None);
        }
    }
}

/// 细腻程序化美术纸/胶片微颗粒
fn apply_paper_grain(pm: &mut Pixmap, strength: f32, is_dark: bool) {
    if strength <= 0.01 {
        return;
    }
    let data = pm.data_mut();
    let amp = (strength * if is_dark { 11.0 } else { 8.5 }) as i32;
    let mut seed: u32 = 0x517cc1b7;
    for px in data.chunks_exact_mut(4) {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let n = ((seed >> 24) as i32 - 128) * amp / 128;
        px[0] = (px[0] as i32 + n).clamp(0, 255) as u8;
        px[1] = (px[1] as i32 + n).clamp(0, 255) as u8;
        px[2] = (px[2] as i32 + n).clamp(0, 255) as u8;
    }
}

/// 绘制原片提取的 5 色色卡圆点
fn draw_palette_dots(
    pm: &mut Pixmap,
    swatches: &[[u8; 3]],
    x: f32,
    y_center: f32,
    dot_r: f32,
    align: TextAlign,
    is_dark: bool,
) -> f32 {
    if swatches.is_empty() {
        return 0.0;
    }
    let gap = dot_r * 1.15;
    let total_w = swatches.len() as f32 * dot_r * 2.0 + (swatches.len() - 1) as f32 * gap;
    let start_x = match align {
        TextAlign::Left => x,
        TextAlign::Center => x - total_w * 0.5,
        TextAlign::Right => x - total_w,
    };
    let ring = if is_dark { [255, 255, 255, 58] } else { [0, 0, 0, 38] };

    for (i, &c) in swatches.iter().enumerate() {
        let cx = start_x + dot_r + i as f32 * (dot_r * 2.0 + gap);
        if let Some(path) = PathBuilder::from_circle(cx, y_center, dot_r) {
            let mut p = Paint::default();
            p.set_color(Color::from_rgba8(c[0], c[1], c[2], 255));
            p.anti_alias = true;
            pm.fill_path(&path, &p, FillRule::Winding, Transform::identity(), None);

            let mut sp = Paint::default();
            sp.set_color(Color::from_rgba8(ring[0], ring[1], ring[2], ring[3]));
            sp.anti_alias = true;
            let st = Stroke { width: (dot_r * 0.14).max(1.0), ..Stroke::default() };
            pm.stroke_path(&path, &sp, &st, Transform::identity(), None);
        }
    }
    total_w
}

/// 核心纯 Rust 渲染入口（preview=true 时使用轻量代理图毫秒级渲染，false 时全分辨率渲染）
pub fn render_photo(photo: &PhotoItem, settings: &FrameSettings, preview: bool) -> RenderOutput {
    let src_img: &RgbaImage = if preview { &photo.proxy_image } else { &photo.full_image };
    let (pw, ph) = src_img.dimensions();

    let text = build_footer_text(photo, settings);
    let colors = resolve_colors(settings, &photo.tone);
    let want_logo = settings.fields.logo
        && !matches!(
            if settings.logo_id == crate::model::LogoId::Auto { photo.detected_logo } else { settings.logo_id },
            crate::model::LogoId::None | crate::model::LogoId::Auto
        );

    let has_footer = want_logo
        || !text.camera.is_empty()
        || !text.lens.is_empty()
        || !text.specs.is_empty()
        || !text.date.is_empty()
        || !text.title.is_empty()
        || !text.subtitle.is_empty()
        || settings.show_palette_dots;

    let layout = compute_layout(pw, ph, photo.aspect_bucket, settings, has_footer);

    // 纯水印模式（关闭边框）：直接原图 + 艺术水印
    if !settings.frame_enabled {
        let mut pm = rgba_to_pixmap(src_img).unwrap_or_else(|| Pixmap::new(pw, ph).unwrap());
        render_watermark(&mut pm, &layout, src_img, photo, settings);
        return RenderOutput {
            image: pixmap_to_rgba(&pm),
            layout,
        };
    }

    let cw = layout.canvas_w;
    let ch = layout.canvas_h;
    let mut pm = match settings.frame_style {
        FrameStyle::AmbientBlur | FrameStyle::GlassCard => {
            make_blurred_backdrop(src_img, cw, ch, settings.blur_radius, settings.blur_brightness)
                .unwrap_or_else(|| Pixmap::new(cw, ch).unwrap())
        }
        _ => {
            let mut p = Pixmap::new(cw, ch).unwrap();
            p.fill(Color::from_rgba8(colors.bg[0], colors.bg[1], colors.bg[2], 255));
            p
        }
    };

    // 氛围底衬轻柔暗角，保障底部文字易读
    if matches!(settings.frame_style, FrameStyle::AmbientBlur | FrameStyle::GlassCard) {
        if let Some(grad) = LinearGradient::new(
            Point::from_xy(0.0, 0.0),
            Point::from_xy(0.0, ch as f32),
            vec![
                GradientStop::new(0.0, Color::from_rgba8(0, 0, 0, 18)),
                GradientStop::new(0.68, Color::from_rgba8(0, 0, 0, 8)),
                GradientStop::new(1.0, Color::from_rgba8(0, 0, 0, 78)),
            ],
            SpreadMode::Pad,
            Transform::identity(),
        ) {
            let mut paint = Paint::default();
            paint.shader = grad;
            if let Some(r) = Rect::from_xywh(0.0, 0.0, cw as f32, ch as f32) {
                pm.fill_rect(r, &paint, Transform::identity(), None);
            }
        }
    }

    // 邮票齿孔底板
    if settings.frame_style == FrameStyle::PostageStamp {
        let desk = if colors.is_dark { [25, 26, 31, 255] } else { [226, 222, 213, 255] };
        pm.fill(Color::from_rgba8(desk[0], desk[1], desk[2], 255));
        let ins = layout.outer_frame_w.max(12.0);
        let (sx, sy, sw, sh) = (ins, ins, cw as f32 - ins * 2.0, ch as f32 - ins * 2.0);
        draw_soft_shadow(&mut pm, sx, sy, sw, sh, 0.0, ins * 0.7, 0.65);
        fill_solid(&mut pm, sx, sy, sw, sh, [colors.bg[0], colors.bg[1], colors.bg[2], 255]);

        let tooth_r = (sw.min(sh) * 0.0135).max(5.0);
        let step = tooth_r * 2.8;
        let nx = (sw / step).round().max(8.0) as u32;
        let ny = (sh / step).round().max(8.0) as u32;
        let mut dp = Paint::default();
        dp.set_color(Color::from_rgba8(desk[0], desk[1], desk[2], 255));
        dp.anti_alias = true;
        for i in 0..=nx {
            let px = sx + sw * (i as f32 / nx as f32);
            if let Some(c1) = PathBuilder::from_circle(px, sy, tooth_r) {
                pm.fill_path(&c1, &dp, FillRule::Winding, Transform::identity(), None);
            }
            if let Some(c2) = PathBuilder::from_circle(px, sy + sh, tooth_r) {
                pm.fill_path(&c2, &dp, FillRule::Winding, Transform::identity(), None);
            }
        }
        for j in 1..ny {
            let py = sy + sh * (j as f32 / ny as f32);
            if let Some(c1) = PathBuilder::from_circle(sx, py, tooth_r) {
                pm.fill_path(&c1, &dp, FillRule::Winding, Transform::identity(), None);
            }
            if let Some(c2) = PathBuilder::from_circle(sx + sw, py, tooth_r) {
                pm.fill_path(&c2, &dp, FillRule::Winding, Transform::identity(), None);
            }
        }
    }

    // 美术纸/胶片颗粒肌理
    if settings.frame_style != FrameStyle::OverlayGlass {
        apply_paper_grain(&mut pm, settings.paper_grain, colors.is_dark);
    }

    // 液态毛玻璃浮卡容器
    if settings.frame_style == FrameStyle::GlassCard {
        if let Some(g) = layout.glass_rect {
            draw_soft_shadow(&mut pm, g.x, g.y, g.w, g.h, g.r, layout.optical_unit * 0.28, 0.72);
            if let Some(path) = rounded_rect(g.x, g.y, g.w, g.h, g.r) {
                let mut gp = Paint::default();
                let gc = if colors.is_dark { [255, 255, 255, 34] } else { [255, 255, 255, 185] };
                gp.set_color(Color::from_rgba8(gc[0], gc[1], gc[2], gc[3]));
                gp.anti_alias = true;
                pm.fill_path(&path, &gp, FillRule::Winding, Transform::identity(), None);
            }
            stroke_rect(&mut pm, g.x, g.y, g.w, g.h, g.r, (layout.stroke_w * 1.3).max(1.2), [255, 255, 255, 92]);
        }
    }

    // 画廊实体外框
    if settings.frame_style == FrameStyle::GalleryFrame && layout.outer_frame_w > 0.0 {
        let fw = layout.outer_frame_w;
        // 外框投射到卡纸上的柔和内影
        stroke_rect(&mut pm, fw, fw, cw as f32 - fw * 2.0, ch as f32 - fw * 2.0, 0.0, fw * 0.35, [0, 0, 0, 46]);
        let fc = [24, 25, 29, 255];
        fill_solid(&mut pm, 0.0, 0.0, cw as f32, fw, fc);
        fill_solid(&mut pm, 0.0, ch as f32 - fw, cw as f32, fw, fc);
        fill_solid(&mut pm, 0.0, 0.0, fw, ch as f32, fc);
        fill_solid(&mut pm, cw as f32 - fw, 0.0, fw, ch as f32, fc);
        stroke_rect(&mut pm, fw, fw, cw as f32 - fw * 2.0, ch as f32 - fw * 2.0, 0.0, layout.stroke_w, [255, 255, 255, 30]);
    }

    // 国家地理金框
    if settings.frame_style == FrameStyle::NatGeoPortal && layout.outer_frame_w > 0.0 {
        let bw = layout.outer_frame_w;
        stroke_rect(
            &mut pm,
            layout.photo_x - bw * 0.5,
            layout.photo_y - bw * 0.5,
            layout.photo_w + bw,
            layout.photo_h + bw,
            0.0,
            bw,
            [255, 204, 0, 255],
        );
    }

    // 杂志顶部刊头
    if settings.frame_style == FrameStyle::MagazineCover {
        if let Some(hb) = layout.header_rect {
            let hf = (hb.h * 0.24).max(10.0);
            let my = hb.y + hb.h * 0.48;
            let left_h = if !photo.exif.custom_subtitle.is_empty() {
                photo.exif.custom_subtitle.to_uppercase()
            } else {
                "VISUAL JOURNAL · VOL. 26".to_string()
            };
            let right_h = format!(
                "{}  ·  {}",
                format_ratio_label(photo.width, photo.height),
                if photo.exif.make.is_empty() { "ARCHIVE" } else { photo.exif.make.as_str() }.to_uppercase()
            );
            let mc = [colors.muted[0], colors.muted[1], colors.muted[2], 235];
            let role = FontRole::Specs(crate::model::FontTheme::ModernSans);
            draw_tracked_text(&mut pm, &left_h, role, hf, hf * 0.13, hb.x, my, TextAlign::Left, mc, None);
            draw_tracked_text(&mut pm, &right_h, role, hf, hf * 0.13, hb.x + hb.w, my, TextAlign::Right, mc, None);
            fill_solid(&mut pm, hb.x, hb.y + hb.h * 0.80, hb.w, layout.stroke_w, colors.rule);
        }
    }

    // 相机取景器顶部信息栏
    if settings.frame_style == FrameStyle::ViewfinderHud && layout.margin_top > 16.0 {
        let hf = (layout.margin_top * 0.28).max(10.0);
        let my = layout.margin_top * 0.52;
        let dr = (hf * 0.24).max(3.2);
        if let Some(c) = PathBuilder::from_circle(layout.photo_x + dr, my, dr) {
            let mut gp = Paint::default();
            gp.set_color(Color::from_rgba8(34, 197, 94, 255));
            gp.anti_alias = true;
            pm.fill_path(&c, &gp, FillRule::Winding, Transform::identity(), None);
        }
        draw_tracked_text(&mut pm, "AF-S   RAW 14-BIT", FontRole::Mono, hf, hf * 0.08, layout.photo_x + dr * 3.2, my, TextAlign::Left, [230, 232, 238, 255], None);
        draw_tracked_text(&mut pm, "-2  ·  ·  0  ·  ·  +2", FontRole::Mono, hf, hf * 0.06, layout.photo_x + layout.photo_w * 0.5, my, TextAlign::Center, [180, 185, 195, 200], None);
        draw_tracked_text(&mut pm, "[ 036 ]  98%", FontRole::Mono, hf, hf * 0.08, layout.photo_x + layout.photo_w, my, TextAlign::Right, [230, 232, 238, 235], None);
    }

    // 照片主体柔影
    if settings.photo_shadow > 0.01 && (layout.margin_left > 0.0 || layout.margin_top > 0.0) {
        draw_soft_shadow(
            &mut pm,
            layout.photo_x,
            layout.photo_y,
            layout.photo_w,
            layout.photo_h,
            layout.photo_radius_px,
            layout.optical_unit * 0.26 * settings.photo_shadow,
            settings.photo_shadow,
        );
    }

    // 45° 卡纸内嵌凹槽
    if settings.mat_bevel && (layout.margin_left > 0.0 || layout.margin_top > 0.0) {
        let bw = (layout.optical_unit * 0.025).round().max(2.0);
        let dark_c = if colors.is_dark { [0, 0, 0, 165] } else { [60, 52, 40, 48] };
        let lit_c = if colors.is_dark { [255, 255, 255, 32] } else { [255, 255, 255, 210] };
        fill_solid(&mut pm, layout.photo_x - bw, layout.photo_y - bw, layout.photo_w + bw * 2.0, bw, dark_c);
        fill_solid(&mut pm, layout.photo_x - bw, layout.photo_y, bw, layout.photo_h + bw, dark_c);
        fill_solid(&mut pm, layout.photo_x - bw, layout.photo_y + layout.photo_h, layout.photo_w + bw * 2.0, bw, lit_c);
        fill_solid(&mut pm, layout.photo_x + layout.photo_w, layout.photo_y - bw, bw, layout.photo_h + bw * 2.0, lit_c);
    }

    // 绘制照片主体（支持圆角裁切）
    if let Some(photo_pm) = rgba_to_pixmap(src_img) {
        let mask = if layout.photo_radius_px > 0.5 {
            let mut m = Mask::new(cw, ch);
            if let Some(ref mut mk) = m {
                if let Some(p) = rounded_rect(layout.photo_x, layout.photo_y, layout.photo_w, layout.photo_h, layout.photo_radius_px) {
                    mk.fill_path(&p, FillRule::Winding, true, Transform::identity());
                }
            }
            m
        } else {
            None
        };
        pm.draw_pixmap(
            layout.photo_x.round() as i32,
            layout.photo_y.round() as i32,
            photo_pm.as_ref(),
            &PixmapPaint::default(),
            Transform::identity(),
            mask.as_ref(),
        );
    }

    // 取景器画内对焦角标与中心细准星
    if settings.frame_style == FrameStyle::ViewfinderHud {
        let pad = (layout.photo_w.min(layout.photo_h) * 0.04).round();
        let arm = (layout.photo_w.min(layout.photo_h) * 0.036).round();
        draw_corner_brackets(&mut pm, layout.photo_x + pad, layout.photo_y + pad, layout.photo_w - pad * 2.0, layout.photo_h - pad * 2.0, arm, (layout.stroke_w * 1.15).max(1.2), [255, 255, 255, 90]);
        let mx = layout.photo_x + layout.photo_w * 0.5;
        let my = layout.photo_y + layout.photo_h * 0.5;
        let cr = (arm * 0.52).max(7.0);
        fill_solid(&mut pm, mx - cr, my - 0.5, cr * 2.0, 1.0, [255, 255, 255, 55]);
        fill_solid(&mut pm, mx - 0.5, my - cr, 1.0, cr * 2.0, [255, 255, 255, 55]);
    }

    // 画面内艺术水印
    render_watermark(&mut pm, &layout, src_img, photo, settings);

    // 画内悬浮磨砂胶囊（overlay-glass 模式）
    if settings.frame_style == FrameStyle::OverlayGlass && has_footer {
        if let Some(g) = layout.glass_rect {
            if let Some(path) = rounded_rect(g.x, g.y, g.w, g.h, g.r) {
                let mut gp = Paint::default();
                gp.set_color(Color::from_rgba8(14, 16, 22, 168));
                gp.anti_alias = true;
                pm.fill_path(&path, &gp, FillRule::Winding, Transform::identity(), None);
            }
            stroke_rect(&mut pm, g.x, g.y, g.w, g.h, g.r, (layout.stroke_w * 1.2).max(1.1), [255, 255, 255, 72]);
        }
    }

    // 照片极细内框线
    if settings.inner_stroke {
        stroke_rect(&mut pm, layout.photo_x, layout.photo_y, layout.photo_w, layout.photo_h, layout.photo_radius_px, layout.stroke_w, colors.stroke);
    }

    // 装裱装饰线与胶片片边代码
    draw_decorations(&mut pm, &layout, settings, &colors);
    if settings.frame_style == FrameStyle::FilmRebate {
        draw_film_rebate(&mut pm, &layout, photo, &colors);
    }

    // 底部铭牌 / 侧边竖栏排版与官方 Logo
    if has_footer {
        if layout.is_side_spine && layout.spine_w > 0.0 {
            draw_side_spine(&mut pm, &layout, photo, settings, &colors, &text);
        } else if layout.footer_h > 0.0 {
            draw_footer(&mut pm, &layout, photo, settings, &colors, &text);
        }
    }

    RenderOutput {
        image: pixmap_to_rgba(&pm),
        layout,
    }
}

fn draw_corner_brackets(pm: &mut Pixmap, x: f32, y: f32, w: f32, h: f32, arm: f32, sw: f32, c: [u8; 4]) {
    let mut pb = PathBuilder::new();
    let corners = [
        (x, y, 1.0, 1.0),
        (x + w, y, -1.0, 1.0),
        (x, y + h, 1.0, -1.0),
        (x + w, y + h, -1.0, -1.0),
    ];
    for (cx, cy, dx, dy) in corners {
        pb.move_to(cx + dx * arm, cy);
        pb.line_to(cx, cy);
        pb.line_to(cx, cy + dy * arm);
    }
    if let Some(path) = pb.finish() {
        let mut p = Paint::default();
        p.set_color(Color::from_rgba8(c[0], c[1], c[2], c[3]));
        p.anti_alias = true;
        let st = Stroke { width: sw, ..Stroke::default() };
        pm.stroke_path(&path, &p, &st, Transform::identity(), None);
    }
}

fn draw_decorations(pm: &mut Pixmap, l: &ComputedLayout, s: &FrameSettings, c: &ResolvedColors) {
    match s.decoration {
        DecorationStyle::None => {}
        DecorationStyle::OuterKeyline => {
            let base = if l.outer_frame_w > 0.0 {
                l.outer_frame_w + (l.margin_top - l.outer_frame_w) * 0.42
            } else {
                l.margin_top.min(if l.margin_left > 0.0 { l.margin_left } else { l.margin_top }) * 0.42
            };
            if base >= 6.0 {
                stroke_rect(pm, base, base, l.canvas_w as f32 - base * 2.0, l.canvas_h as f32 - base * 2.0, 0.0, l.stroke_w, c.rule);
            }
        }
        DecorationStyle::DoubleMat => {
            let pad = l.margin_top.min(if l.margin_left > 0.0 { l.margin_left } else { l.margin_top }) * 0.19;
            if pad >= 4.0 {
                stroke_rect(pm, l.photo_x - pad, l.photo_y - pad, l.photo_w + pad * 2.0, l.photo_h + pad * 2.0, 0.0, l.stroke_w, c.rule);
            }
        }
        DecorationStyle::ViewfinderMarks => {
            let off = l.margin_top.min(if l.margin_left > 0.0 { l.margin_left } else { l.margin_top }) * 0.24;
            let arm = (l.optical_unit * 0.18).max(8.0);
            if l.margin_left >= off + 2.0 && l.margin_top >= off + 2.0 {
                let col = if c.is_dark { [255, 255, 255, 72] } else { [20, 22, 26, 68] };
                draw_corner_brackets(pm, l.photo_x - off, l.photo_y - off, l.photo_w + off * 2.0, l.photo_h + off * 2.0, arm, (l.stroke_w * 1.15).max(1.2), col);
            }
        }
        DecorationStyle::FooterRule => {
            if !l.is_side_spine && l.footer_h > 0.0 {
                let ry = (l.footer_y + l.footer_h * 0.09).round();
                fill_solid(pm, l.footer_x, ry, l.footer_w, l.stroke_w, c.rule);
            }
        }
    }
}

fn draw_film_rebate(pm: &mut Pixmap, l: &ComputedLayout, photo: &PhotoItem, c: &ResolvedColors) {
    if l.margin_top < 16.0 {
        return;
    }
    let fs = (l.margin_top * 0.26).max(9.0);
    let y = l.margin_top * 0.50;
    let col = [c.muted[0], c.muted[1], c.muted[2], 235];
    let stock = if photo.exif.make.eq_ignore_ascii_case("nikon") {
        "NIKON DIGITAL ARCHIVE · 400"
    } else if photo.exif.make.eq_ignore_ascii_case("vivo") {
        "ZEISS OPTICS · PORTRA T*"
    } else {
        "FINE ART NEGATIVE · 400"
    };
    draw_tracked_text(pm, "▶  36A", FontRole::Mono, fs, fs * 0.10, l.photo_x, y, TextAlign::Left, col, None);
    draw_tracked_text(pm, stock, FontRole::Mono, fs, fs * 0.12, l.photo_x + l.photo_w * 0.5, y, TextAlign::Center, col, None);
    draw_tracked_text(pm, "37  ◀", FontRole::Mono, fs, fs * 0.10, l.photo_x + l.photo_w, y, TextAlign::Right, col, None);

    if l.margin_left > 18.0 {
        let hw = (l.margin_left * 0.24).max(4.0);
        let hh = hw * 1.45;
        let cnt = ((l.photo_h / (hh * 3.8)).round() as u32).clamp(4, 10);
        let step = l.photo_h / (cnt + 1) as f32;
        for i in 1..=cnt {
            let hy = l.photo_y + step * i as f32 - hh * 0.5;
            fill_solid(pm, l.margin_left * 0.36, hy, hw, hh, [255, 255, 255, 18]);
            fill_solid(pm, l.photo_x + l.photo_w + l.margin_right * 0.64 - hw, hy, hw, hh, [255, 255, 255, 18]);
        }
    }
}

fn draw_side_spine(
    pm: &mut Pixmap,
    l: &ComputedLayout,
    photo: &PhotoItem,
    s: &FrameSettings,
    c: &ResolvedColors,
    text: &FooterText,
) {
    let cx = l.spine_x + l.spine_w * 0.54;
    let mut cy = l.spine_y + l.spine_w * 0.12;

    if s.fields.logo {
        let max_h = (l.spine_w * 0.36 * s.logo_scale).round().max(12.0) as u32;
        if let Some((lpm, _)) = rasterize_logo(s.logo_id, photo.detected_logo, c.is_dark, s.logo_tone, max_h, s.custom_logo_path.as_deref()) {
            let max_w = l.spine_w * 0.65 * s.logo_scale;
            let scale = if lpm.width() as f32 > max_w { max_w / lpm.width() as f32 } else { 1.0 };
            let dw = lpm.width() as f32 * scale;
            let dh = lpm.height() as f32 * scale;
            pm.draw_pixmap(
                0,
                0,
                lpm.as_ref(),
                &PixmapPaint { quality: FilterQuality::Bilinear, ..PixmapPaint::default() },
                Transform::from_scale(scale, scale).post_translate(cx - dw * 0.5, cy),
                None,
            );
            cy += dh + l.spine_w * 0.22;
        }
    }

    let rlen = l.spine_h * 0.08;
    fill_solid(pm, cx - 0.5, cy, l.stroke_w, rlen, c.rule);
    cy += rlen + l.spine_w * 0.22;

    let main_v = [text.title.as_str(), text.camera.as_str()]
        .into_iter()
        .filter(|x| !x.is_empty())
        .collect::<Vec<_>>()
        .join("  —  ");
    let sub_v = [text.specs.as_str(), text.lens.as_str(), text.date.as_str(), text.subtitle.as_str()]
        .into_iter()
        .filter(|x| !x.is_empty())
        .collect::<Vec<_>>()
        .join("  ·  ");

    let avail = (l.spine_y + l.spine_h - cy - if s.show_palette_dots { l.spine_w * 1.4 } else { l.spine_w * 0.25 }).max(60.0);
    let ps = (l.optical_unit * 0.25 * s.font_scale).max(10.0);
    let ss = (l.optical_unit * 0.18 * s.font_scale).max(8.0);
    let r_p = FontRole::Primary(s.font_theme, true);
    let r_s = FontRole::Specs(s.font_theme);
    let tc = [c.text[0], c.text[1], c.text[2], 255];
    let mc = [c.muted[0], c.muted[1], c.muted[2], 240];

    if !main_v.is_empty() && !sub_v.is_empty() {
        let p_sz = fit_font_size(&main_v, r_p, ps, s.letter_spacing + 0.04, avail);
        let s_sz = fit_font_size(&sub_v, r_s, ss, s.letter_spacing + 0.04, avail);
        let lane = l.optical_unit * 0.16 * s.font_scale;
        draw_rotated_90_text(pm, &main_v, r_p, p_sz, p_sz * (s.letter_spacing + 0.04), cx + lane, cy, tc);
        draw_rotated_90_text(pm, &sub_v, r_s, s_sz, s_sz * (s.letter_spacing + 0.04), cx - lane, cy, mc);
    } else if !main_v.is_empty() || !sub_v.is_empty() {
        let single = if !main_v.is_empty() { &main_v } else { &sub_v };
        let p_sz = fit_font_size(single, r_p, ps, s.letter_spacing + 0.04, avail);
        draw_rotated_90_text(pm, single, r_p, p_sz, p_sz * (s.letter_spacing + 0.04), cx, cy, tc);
    }

    if s.show_palette_dots && !photo.tone.palette_swatches.is_empty() {
        let dot_r = (l.spine_w * 0.068).max(4.0);
        let gap = dot_r * 1.3;
        let total_h = photo.tone.palette_swatches.len() as f32 * dot_r * 2.0 + (photo.tone.palette_swatches.len() - 1) as f32 * gap;
        let sy = l.spine_y + l.spine_h - total_h;
        for (i, &col) in photo.tone.palette_swatches.iter().enumerate() {
            let py = sy + dot_r + i as f32 * (dot_r * 2.0 + gap);
            if let Some(cp) = PathBuilder::from_circle(cx, py, dot_r) {
                let mut p = Paint::default();
                p.set_color(Color::from_rgba8(col[0], col[1], col[2], 255));
                p.anti_alias = true;
                pm.fill_path(&cp, &p, FillRule::Winding, Transform::identity(), None);
            }
        }
    }
}

fn draw_footer(
    pm: &mut Pixmap,
    l: &ComputedLayout,
    photo: &PhotoItem,
    s: &FrameSettings,
    c: &ResolvedColors,
    text: &FooterText,
) {
    let base = l.optical_unit;
    let ps = (base * 0.25 * s.font_scale).max(10.0);
    let ss = (base * 0.18 * s.font_scale).max(8.0);
    let cy = l.footer_y + l.footer_h * if s.decoration == DecorationStyle::FooterRule { 0.56 } else { 0.50 };
    let tc = [c.text[0], c.text[1], c.text[2], 255];
    let mc = [c.muted[0], c.muted[1], c.muted[2], 240];
    let r_p = FontRole::Primary(s.font_theme, true);
    let r_s = FontRole::Specs(s.font_theme);
    let r_sub = FontRole::Primary(s.font_theme, false);

    let load_logo = |boost: f32| -> Option<Pixmap> {
        if !s.fields.logo {
            return None;
        }
        let eff = if s.logo_id == crate::model::LogoId::Auto { photo.detected_logo } else { s.logo_id };
        let hf = crate::logos::logo_info(eff).height_factor;
        let th = (l.footer_h * hf * boost * s.logo_scale).round().max(10.0) as u32;
        rasterize_logo(s.logo_id, photo.detected_logo, c.is_dark, s.logo_tone, th, s.custom_logo_path.as_deref()).map(|(p, _)| p)
    };

    let join_mid = |items: &[&str]| -> String {
        items.iter().copied().filter(|x| !x.is_empty()).collect::<Vec<_>>().join("  ·  ")
    };

    match l.effective_comp {
        Composition::PaletteCard => {
            let dot_r = (base * 0.088).max(4.5);
            let left_p = if !text.camera.is_empty() { &text.camera } else { &text.title };
            let right_p = &text.specs;
            let right_s = join_mid(&[&text.lens, &text.date, &text.subtitle]);
            let off = base * 0.165 * s.font_scale;

            if !photo.tone.palette_swatches.is_empty() {
                draw_palette_dots(pm, &photo.tone.palette_swatches, l.footer_x, if left_p.is_empty() { cy } else { cy - off }, dot_r, TextAlign::Left, c.is_dark);
            }
            if !left_p.is_empty() {
                let sz = fit_font_size(left_p, r_p, ps * 0.94, s.letter_spacing, l.footer_w * 0.46);
                draw_tracked_text(pm, left_p, r_p, sz, sz * s.letter_spacing, l.footer_x, if photo.tone.palette_swatches.is_empty() { cy } else { cy + off }, TextAlign::Left, tc, None);
            }

            let mut rx = l.footer_x + l.footer_w;
            if let Some(lpm) = load_logo(0.96) {
                let lw = lpm.width() as f32;
                let lh = lpm.height() as f32;
                pm.draw_pixmap((rx - lw).round() as i32, (cy - lh * 0.5).round() as i32, lpm.as_ref(), &PixmapPaint::default(), Transform::identity(), None);
                rx -= lw + base * 0.22;
            }
            let max_rw = l.footer_w * 0.46;
            if !right_p.is_empty() && !right_s.is_empty() {
                let sz1 = fit_font_size(right_p, r_s, ps * 0.92, s.letter_spacing + 0.01, max_rw);
                let sz2 = fit_font_size(&right_s, r_sub, ss * 0.95, s.letter_spacing + 0.02, max_rw);
                draw_tracked_text(pm, right_p, r_s, sz1, sz1 * (s.letter_spacing + 0.01), rx, cy - off, TextAlign::Right, tc, None);
                draw_tracked_text(pm, &right_s, r_sub, sz2, sz2 * (s.letter_spacing + 0.02), rx, cy + off, TextAlign::Right, mc, None);
            } else if !right_p.is_empty() || !right_s.is_empty() {
                let single = if !right_p.is_empty() { right_p.as_str() } else { right_s.as_str() };
                let sz = fit_font_size(single, r_s, ps * 0.94, s.letter_spacing, max_rw);
                draw_tracked_text(pm, single, r_s, sz, sz * s.letter_spacing, rx, cy, TextAlign::Right, tc, None);
            }
        }

        Composition::Split => {
            let left_p = if !text.camera.is_empty() { text.camera.as_str() } else { text.title.as_str() };
            let left_s = if !text.camera.is_empty() {
                join_mid(&[&text.lens, &text.title])
            } else {
                text.lens.clone()
            };
            let right_p = text.specs.as_str();
            let right_s = join_mid(&[&text.date, &text.subtitle]);

            let mut lx = l.footer_x;
            if s.accent_bar {
                let bw = (base * 0.032).max(2.5);
                let bh = l.footer_h * 0.42;
                fill_solid(pm, lx, cy - bh * 0.5, bw, bh, [c.accent[0], c.accent[1], c.accent[2], 255]);
                lx += bw + base * 0.14;
            }
            if let Some(lpm) = load_logo(1.0) {
                let lw = lpm.width() as f32;
                let lh = lpm.height() as f32;
                pm.draw_pixmap(lx.round() as i32, (cy - lh * 0.5).round() as i32, lpm.as_ref(), &PixmapPaint::default(), Transform::identity(), None);
                lx += lw;
                if !left_p.is_empty() || !left_s.is_empty() {
                    let gap = base * 0.24;
                    let dh = l.footer_h * 0.36;
                    fill_solid(pm, lx + gap * 0.48, cy - dh * 0.5, l.stroke_w, dh, c.rule);
                    lx += gap;
                }
            }

            let max_lw = (l.footer_w * 0.52 - (lx - l.footer_x)).max(70.0);
            let off = base * 0.155 * s.font_scale;
            if !left_p.is_empty() && !left_s.is_empty() {
                let sz1 = fit_font_size(left_p, r_p, ps, s.letter_spacing, max_lw);
                let sz2 = fit_font_size(&left_s, r_sub, ss, s.letter_spacing + 0.01, max_lw);
                draw_tracked_text(pm, left_p, r_p, sz1, sz1 * s.letter_spacing, lx, cy - off, TextAlign::Left, tc, None);
                draw_tracked_text(pm, &left_s, r_sub, sz2, sz2 * (s.letter_spacing + 0.01), lx, cy + off, TextAlign::Left, mc, None);
            } else if !left_p.is_empty() || !left_s.is_empty() {
                let single = if !left_p.is_empty() { left_p } else { left_s.as_str() };
                let sz = fit_font_size(single, r_p, ps, s.letter_spacing, max_lw);
                draw_tracked_text(pm, single, r_p, sz, sz * s.letter_spacing, lx, cy, TextAlign::Left, tc, None);
            }

            if s.show_palette_dots && !photo.tone.palette_swatches.is_empty() && l.footer_w > 640.0 {
                draw_palette_dots(pm, &photo.tone.palette_swatches, l.footer_x + l.footer_w * 0.5, cy, (base * 0.062).max(3.5), TextAlign::Center, c.is_dark);
            }

            let rx = l.footer_x + l.footer_w;
            let max_rw = l.footer_w * 0.46;
            if !right_p.is_empty() && !right_s.is_empty() {
                let sz1 = fit_font_size(right_p, r_s, ps * 0.94, s.letter_spacing + 0.01, max_rw);
                let sz2 = fit_font_size(&right_s, r_sub, ss, s.letter_spacing + 0.02, max_rw);
                draw_tracked_text(pm, right_p, r_s, sz1, sz1 * (s.letter_spacing + 0.01), rx, cy - off, TextAlign::Right, tc, None);
                draw_tracked_text(pm, &right_s, r_sub, sz2, sz2 * (s.letter_spacing + 0.02), rx, cy + off, TextAlign::Right, mc, None);
            } else if !right_p.is_empty() || !right_s.is_empty() {
                let single = if !right_p.is_empty() { right_p } else { right_s.as_str() };
                let sz = fit_font_size(single, r_s, ps * 0.96, s.letter_spacing + 0.01, max_rw);
                draw_tracked_text(pm, single, r_s, sz, sz * (s.letter_spacing + 0.01), rx, cy, TextAlign::Right, tc, None);
            }
        }

        Composition::Centered => {
            let cx = l.footer_x + l.footer_w * 0.5;
            let top_line = [text.title.as_str(), text.camera.as_str()]
                .into_iter()
                .filter(|x| !x.is_empty())
                .collect::<Vec<_>>()
                .join("  —  ");
            let bot_line = join_mid(&[
                &text.specs,
                if top_line.is_empty() { &text.lens } else { "" },
                &text.date,
                &text.subtitle,
            ]);
            let max_w = l.footer_w * 0.92;
            let lpm_opt = load_logo(0.84);

            if let Some(lpm) = lpm_opt {
                let row1 = cy - l.footer_h * 0.18;
                let row2 = cy + l.footer_h * 0.20;
                let lw = lpm.width() as f32;
                let lh = lpm.height() as f32;
                if top_line.is_empty() && bot_line.is_empty() {
                    pm.draw_pixmap((cx - lw * 0.5).round() as i32, (cy - lh * 0.5).round() as i32, lpm.as_ref(), &PixmapPaint::default(), Transform::identity(), None);
                } else {
                    let p_sz = fit_font_size(&top_line, r_p, ps * 0.90, s.letter_spacing, max_w * 0.72);
                    let tw = measure_tracked(&top_line, r_p, p_sz, p_sz * s.letter_spacing);
                    let gap = if top_line.is_empty() { 0.0 } else { base * 0.20 };
                    let sx = cx - (lw + gap + tw) * 0.5;
                    pm.draw_pixmap(sx.round() as i32, (row1 - lh * 0.5).round() as i32, lpm.as_ref(), &PixmapPaint::default(), Transform::identity(), None);
                    if !top_line.is_empty() {
                        draw_tracked_text(pm, &top_line, r_p, p_sz, p_sz * s.letter_spacing, sx + lw + gap, row1, TextAlign::Left, tc, None);
                    }
                    if !bot_line.is_empty() {
                        let s_sz = fit_font_size(&bot_line, r_s, ss * 0.96, s.letter_spacing + 0.02, max_w);
                        draw_tracked_text(pm, &bot_line, r_s, s_sz, s_sz * (s.letter_spacing + 0.02), cx, row2, TextAlign::Center, mc, None);
                    }
                }
            } else if !top_line.is_empty() && !bot_line.is_empty() {
                let off = base * 0.16 * s.font_scale;
                let p_sz = fit_font_size(&top_line, r_p, ps, s.letter_spacing, max_w);
                let s_sz = fit_font_size(&bot_line, r_s, ss, s.letter_spacing + 0.02, max_w);
                draw_tracked_text(pm, &top_line, r_p, p_sz, p_sz * s.letter_spacing, cx, cy - off, TextAlign::Center, tc, None);
                draw_tracked_text(pm, &bot_line, r_s, s_sz, s_sz * (s.letter_spacing + 0.02), cx, cy + off, TextAlign::Center, mc, None);
            } else {
                let single = if !top_line.is_empty() { &top_line } else { &bot_line };
                let p_sz = fit_font_size(single, r_p, ps, s.letter_spacing, max_w);
                draw_tracked_text(pm, single, r_p, p_sz, p_sz * s.letter_spacing, cx, cy, TextAlign::Center, tc, None);
            }

            if s.show_palette_dots && !photo.tone.palette_swatches.is_empty() {
                draw_palette_dots(pm, &photo.tone.palette_swatches, l.footer_x + l.footer_w, cy, (base * 0.056).max(3.5), TextAlign::Right, c.is_dark);
            }
        }

        Composition::MinimalLine => {
            let mut lx = l.footer_x;
            if let Some(lpm) = load_logo(0.92) {
                let lw = lpm.width() as f32;
                let lh = lpm.height() as f32;
                pm.draw_pixmap(lx.round() as i32, (cy - lh * 0.5).round() as i32, lpm.as_ref(), &PixmapPaint::default(), Transform::identity(), None);
                lx += lw + base * 0.22;
            }
            let left_t = join_mid(&[&text.title, &text.camera, &text.lens]);
            let right_t = join_mid(&[&text.specs, &text.date, &text.subtitle]);

            if !left_t.is_empty() {
                let max_l = (l.footer_w * 0.50 - (lx - l.footer_x)).max(70.0);
                let sz = fit_font_size(&left_t, r_p, ss * 1.08, s.letter_spacing + 0.02, max_l);
                draw_tracked_text(pm, &left_t, r_p, sz, sz * (s.letter_spacing + 0.02), lx, cy, TextAlign::Left, tc, None);
            }
            let mut rx = l.footer_x + l.footer_w;
            if s.show_palette_dots && !photo.tone.palette_swatches.is_empty() {
                let sw = draw_palette_dots(pm, &photo.tone.palette_swatches, rx, cy, (base * 0.062).max(3.5), TextAlign::Right, c.is_dark);
                rx -= sw + base * 0.20;
            }
            if !right_t.is_empty() {
                let max_r = (rx - (l.footer_x + l.footer_w * 0.48)).max(70.0);
                let sz = fit_font_size(&right_t, r_s, ss * 1.04, s.letter_spacing + 0.03, max_r);
                draw_tracked_text(pm, &right_t, r_s, sz, sz * (s.letter_spacing + 0.03), rx, cy, TextAlign::Right, mc, None);
            }
        }

        Composition::Editorial => {
            let left_m = if !text.title.is_empty() { text.title.as_str() } else { text.camera.as_str() };
            let left_s = if !text.title.is_empty() {
                join_mid(&[&text.subtitle, &text.date])
            } else {
                join_mid(&[&text.lens, &text.date])
            };
            let right_m = if !text.title.is_empty() {
                if !text.camera.is_empty() { text.camera.as_str() } else { text.specs.as_str() }
            } else {
                text.specs.as_str()
            };
            let right_s = if !text.title.is_empty() { text.specs.as_str() } else { text.subtitle.as_str() };
            let off = base * 0.16 * s.font_scale;
            let max_l = l.footer_w * 0.46;

            if !left_m.is_empty() && !left_s.is_empty() {
                let sz1 = fit_font_size(left_m, r_p, ps * 1.06, s.letter_spacing, max_l);
                let sz2 = fit_font_size(&left_s, r_sub, ss, s.letter_spacing + 0.02, max_l);
                draw_tracked_text(pm, left_m, r_p, sz1, sz1 * s.letter_spacing, l.footer_x, cy - off, TextAlign::Left, tc, None);
                draw_tracked_text(pm, &left_s, r_sub, sz2, sz2 * (s.letter_spacing + 0.02), l.footer_x, cy + off, TextAlign::Left, mc, None);
            } else if !left_m.is_empty() {
                let sz = fit_font_size(left_m, r_p, ps * 1.06, s.letter_spacing, max_l);
                draw_tracked_text(pm, left_m, r_p, sz, sz * s.letter_spacing, l.footer_x, cy, TextAlign::Left, tc, None);
            }

            let mut rx = l.footer_x + l.footer_w;
            if let Some(lpm) = load_logo(0.92) {
                let lw = lpm.width() as f32;
                let lh = lpm.height() as f32;
                pm.draw_pixmap((rx - lw).round() as i32, (cy - lh * 0.5).round() as i32, lpm.as_ref(), &PixmapPaint::default(), Transform::identity(), None);
                rx -= lw + base * 0.22;
            }
            let max_r = l.footer_w * 0.44;
            if !right_m.is_empty() && !right_s.is_empty() {
                let sz1 = fit_font_size(right_m, r_s, ps * 0.90, s.letter_spacing, max_r);
                let sz2 = fit_font_size(right_s, r_s, ss * 0.96, s.letter_spacing + 0.02, max_r);
                draw_tracked_text(pm, right_m, r_s, sz1, sz1 * s.letter_spacing, rx, cy - off, TextAlign::Right, tc, None);
                draw_tracked_text(pm, right_s, r_s, sz2, sz2 * (s.letter_spacing + 0.02), rx, cy + off, TextAlign::Right, mc, None);
            } else if !right_m.is_empty() || !right_s.is_empty() {
                let single = if !right_m.is_empty() { right_m } else { right_s };
                let sz = fit_font_size(single, r_s, ps * 0.90, s.letter_spacing, max_r);
                draw_tracked_text(pm, single, r_s, sz, sz * s.letter_spacing, rx, cy, TextAlign::Right, tc, None);
            }

            if s.show_palette_dots && !photo.tone.palette_swatches.is_empty() && l.footer_w > 640.0 {
                draw_palette_dots(pm, &photo.tone.palette_swatches, l.footer_x + l.footer_w * 0.5, cy, (base * 0.06).max(3.5), TextAlign::Center, c.is_dark);
            }
        }
    }
}
