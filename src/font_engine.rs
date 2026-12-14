use crate::model::FontTheme;
use ab_glyph::{Font, FontArc, PxScale, ScaleFont};
use std::path::Path;
use std::sync::OnceLock;
use tiny_skia::Pixmap;

/// 全局系统字体缓存（直接读取 Windows 本机字体，零体积膨胀且完美支持中文）
pub struct FontBank {
    pub sans: FontArc,
    pub sans_bold: FontArc,
    pub serif: FontArc,
    pub mono: FontArc,
    pub cjk_sans: FontArc,
    pub cjk_serif: FontArc,
    pub calligraphy_latin: FontArc,
    pub calligraphy_cjk: FontArc,
}

static FONT_BANK: OnceLock<FontBank> = OnceLock::new();

fn try_load_font(candidates: &[&str]) -> Option<FontArc> {
    for &p in candidates {
        if Path::new(p).exists() {
            if let Ok(bytes) = std::fs::read(p) {
                if let Ok(f) = FontArc::try_from_vec(bytes) {
                    return Some(f);
                }
            }
        }
    }
    None
}

pub fn fonts() -> &'static FontBank {
    FONT_BANK.get_or_init(|| {
        let fallback_cjk = try_load_font(&[
            r"C:\Windows\Fonts\msyh.ttc",
            r"C:\Windows\Fonts\msyh.ttf",
            r"C:\Windows\Fonts\simhei.ttf",
            r"C:\Windows\Fonts\simsun.ttc",
            r"C:\Windows\Fonts\arial.ttf",
        ])
        .expect("未找到可用的 Windows 系统字体");

        let sans = try_load_font(&[
            r"C:\Windows\Fonts\segoeui.ttf",
            r"C:\Windows\Fonts\arial.ttf",
        ])
        .unwrap_or_else(|| fallback_cjk.clone());

        let sans_bold = try_load_font(&[
            r"C:\Windows\Fonts\seguisb.ttf",
            r"C:\Windows\Fonts\segoeuib.ttf",
            r"C:\Windows\Fonts\msyhbd.ttc",
            r"C:\Windows\Fonts\arialbd.ttf",
        ])
        .unwrap_or_else(|| sans.clone());

        let serif = try_load_font(&[
            r"C:\Windows\Fonts\georgia.ttf",
            r"C:\Windows\Fonts\times.ttf",
            r"C:\Windows\Fonts\simsun.ttc",
        ])
        .unwrap_or_else(|| sans.clone());

        let mono = try_load_font(&[
            r"C:\Windows\Fonts\consola.ttf",
            r"C:\Windows\Fonts\cour.ttf",
        ])
        .unwrap_or_else(|| sans.clone());

        let cjk_serif = try_load_font(&[
            r"C:\Windows\Fonts\simsun.ttc",
            r"C:\Windows\Fonts\STSONG.TTF",
            r"C:\Windows\Fonts\simkai.ttf",
        ])
        .unwrap_or_else(|| fallback_cjk.clone());

        let calligraphy_latin = try_load_font(&[
            r"C:\Windows\Fonts\segoesc.ttf",
            r"C:\Windows\Fonts\georgiai.ttf",
            r"C:\Windows\Fonts\timesi.ttf",
        ])
        .unwrap_or_else(|| serif.clone());

        let calligraphy_cjk = try_load_font(&[
            r"C:\Windows\Fonts\simkai.ttf",
            r"C:\Windows\Fonts\STKAITI.TTF",
            r"C:\Windows\Fonts\STXINGKA.TTF",
            r"C:\Windows\Fonts\simsun.ttc",
        ])
        .unwrap_or_else(|| cjk_serif.clone());

        FontBank {
            sans,
            sans_bold,
            serif,
            mono,
            cjk_sans: fallback_cjk,
            cjk_serif,
            calligraphy_latin,
            calligraphy_cjk,
        }
    })
}

/// 加载供 egui 界面显示中文的字体字节
pub fn load_ui_cjk_font_bytes() -> Option<Vec<u8>> {
    for p in [
        r"C:\Windows\Fonts\msyh.ttc",
        r"C:\Windows\Fonts\msyh.ttf",
        r"C:\Windows\Fonts\simhei.ttf",
        r"C:\Windows\Fonts\simsun.ttc",
    ] {
        if let Ok(b) = std::fs::read(p) {
            return Some(b);
        }
    }
    None
}

#[derive(Debug, Clone, Copy)]
pub enum TextAlign {
    Left,
    Center,
    Right,
}

#[derive(Debug, Clone, Copy)]
pub enum FontRole {
    Primary(FontTheme, bool),
    Specs(FontTheme),
    CalligraphyLatin,
    CalligraphyCjk,
    SealSerif,
    Mono,
}

fn pick_font_for_char(bank: &FontBank, role: FontRole, ch: char) -> &FontArc {
    let primary: &FontArc = match role {
        FontRole::Primary(FontTheme::ModernSans, true) => &bank.sans_bold,
        FontRole::Primary(FontTheme::ModernSans, false) => &bank.sans,
        FontRole::Primary(FontTheme::GallerySerif, _) => &bank.serif,
        FontRole::Primary(FontTheme::TechMono, true) => &bank.sans_bold,
        FontRole::Primary(FontTheme::TechMono, false) => &bank.mono,
        FontRole::Specs(FontTheme::TechMono) | FontRole::Mono => &bank.mono,
        FontRole::Specs(_) => &bank.sans,
        FontRole::CalligraphyLatin => &bank.calligraphy_latin,
        FontRole::CalligraphyCjk => &bank.calligraphy_cjk,
        FontRole::SealSerif => &bank.cjk_serif,
    };

    if primary.glyph_id(ch).0 != 0 {
        return primary;
    }
    if matches!(role, FontRole::Primary(FontTheme::GallerySerif, _) | FontRole::SealSerif)
        && bank.cjk_serif.glyph_id(ch).0 != 0
    {
        return &bank.cjk_serif;
    }
    if bank.cjk_sans.glyph_id(ch).0 != 0 {
        return &bank.cjk_sans;
    }
    primary
}

/// 精确测量带字距（tracking）的字符串像素宽度
pub fn measure_tracked(text: &str, role: FontRole, size: f32, tracking_px: f32) -> f32 {
    if text.is_empty() {
        return 0.0;
    }
    let bank = fonts();
    let scale = PxScale::from(size);
    let chars: Vec<char> = text.chars().collect();
    let mut w = 0.0f32;
    for (i, &ch) in chars.iter().enumerate() {
        let f = pick_font_for_char(bank, role, ch).as_scaled(scale);
        w += f.h_advance(f.glyph_id(ch));
        if i + 1 < chars.len() {
            w += tracking_px;
        }
    }
    w
}

/// 自适应防溢出字号计算
pub fn fit_font_size(text: &str, role: FontRole, base_size: f32, tracking_em: f32, max_w: f32) -> f32 {
    if text.is_empty() || max_w <= 20.0 {
        return base_size;
    }
    let w = measure_tracked(text, role, base_size, base_size * tracking_em);
    if w <= max_w {
        return base_size;
    }
    (base_size * max_w / w).max(base_size * 0.58)
}

/// 在 Pixmap 指定垂直居中基线上绘制带字距文字（支持透明度与可选柔和投影）
pub fn draw_tracked_text(
    pm: &mut Pixmap,
    text: &str,
    role: FontRole,
    size: f32,
    tracking_px: f32,
    x: f32,
    y_center: f32,
    align: TextAlign,
    color: [u8; 4],
    shadow: Option<([u8; 4], f32)>,
) {
    if text.is_empty() || color[3] == 0 {
        return;
    }
    if let Some((scol, offset)) = shadow {
        draw_tracked_text_pass(pm, text, role, size, tracking_px, x, y_center + offset, align, scol);
    }
    draw_tracked_text_pass(pm, text, role, size, tracking_px, x, y_center, align, color);
}

fn draw_tracked_text_pass(
    pm: &mut Pixmap,
    text: &str,
    role: FontRole,
    size: f32,
    tracking_px: f32,
    x: f32,
    y_center: f32,
    align: TextAlign,
    color: [u8; 4],
) {
    let bank = fonts();
    let scale = PxScale::from(size);
    let total_w = measure_tracked(text, role, size, tracking_px);

    let mut cursor_x = match align {
        TextAlign::Left => x,
        TextAlign::Center => x - total_w * 0.5,
        TextAlign::Right => x - total_w,
    };

    let ref_scaled = bank.sans.as_scaled(scale);
    let baseline_y = y_center + (ref_scaled.ascent() + ref_scaled.descent()) * 0.5;

    let pw = pm.width() as i32;
    let ph = pm.height() as i32;
    let data = pm.data_mut();

    for ch in text.chars() {
        let font = pick_font_for_char(bank, role, ch);
        let sf = font.as_scaled(scale);
        let gid = sf.glyph_id(ch);
        let glyph = gid.with_scale_and_position(scale, ab_glyph::point(cursor_x, baseline_y));

        if let Some(outlined) = font.outline_glyph(glyph) {
            let bounds = outlined.px_bounds();
            let ox = bounds.min.x as i32;
            let oy = bounds.min.y as i32;
            outlined.draw(|gx, gy, cov| {
                let px = ox + gx as i32;
                let py = oy + gy as i32;
                if px < 0 || py < 0 || px >= pw || py >= ph {
                    return;
                }
                let alpha = (cov * (color[3] as f32 / 255.0)).clamp(0.0, 1.0);
                if alpha <= 0.002 {
                    return;
                }
                blend_premul(data, ((py * pw + px) * 4) as usize, color[0], color[1], color[2], alpha);
            });
        }
        cursor_x += sf.h_advance(gid) + tracking_px;
    }
}

/// 绘制顺时针旋转 90° 的竖向文字（用于东方竖卷侧边栏）
pub fn draw_rotated_90_text(
    pm: &mut Pixmap,
    text: &str,
    role: FontRole,
    size: f32,
    tracking_px: f32,
    center_x: f32,
    start_y: f32,
    color: [u8; 4],
) {
    if text.is_empty() {
        return;
    }
    let w = measure_tracked(text, role, size, tracking_px).ceil() as u32 + 12;
    let h = (size * 1.6).ceil() as u32 + 8;
    let Some(mut tmp) = Pixmap::new(w.max(2), h.max(2)) else {
        return;
    };
    draw_tracked_text(
        &mut tmp,
        text,
        role,
        size,
        tracking_px,
        4.0,
        h as f32 * 0.5,
        TextAlign::Left,
        color,
        None,
    );
    // 顺时针旋转 90° 贴入目标 Pixmap
    let pw = pm.width() as i32;
    let ph = pm.height() as i32;
    let dst = pm.data_mut();
    let src = tmp.data();
    let ox = (center_x - h as f32 * 0.5).round() as i32;
    let oy = start_y.round() as i32;

    for sy in 0..h {
        for sx in 0..w {
            let si = ((sy * w + sx) * 4) as usize;
            let sa = src[si + 3];
            if sa == 0 {
                continue;
            }
            let dx = ox + (h - 1 - sy) as i32;
            let dy = oy + sx as i32;
            if dx < 0 || dy < 0 || dx >= pw || dy >= ph {
                continue;
            }
            let af = sa as f32 / 255.0;
            let r = (src[si] as f32 / af).min(255.0) as u8;
            let g = (src[si + 1] as f32 / af).min(255.0) as u8;
            let b = (src[si + 2] as f32 / af).min(255.0) as u8;
            blend_premul(dst, ((dy * pw + dx) * 4) as usize, r, g, b, af);
        }
    }
}

/// Premultiplied RGBA src-over 混合
#[inline]
pub fn blend_premul(dst: &mut [u8], idx: usize, sr: u8, sg: u8, sb: u8, sa: f32) {
    let inv = 1.0 - sa;
    let dr = dst[idx] as f32;
    let dg = dst[idx + 1] as f32;
    let db = dst[idx + 2] as f32;
    let da = dst[idx + 3] as f32;

    dst[idx] = (sr as f32 * sa + dr * inv).clamp(0.0, 255.0) as u8;
    dst[idx + 1] = (sg as f32 * sa + dg * inv).clamp(0.0, 255.0) as u8;
    dst[idx + 2] = (sb as f32 * sa + db * inv).clamp(0.0, 255.0) as u8;
    dst[idx + 3] = (sa * 255.0 + da * inv).clamp(0.0, 255.0) as u8;
}
