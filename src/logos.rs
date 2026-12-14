use crate::model::{LogoId, LogoTone};
use std::path::Path;
use tiny_skia::{Pixmap, Transform};

/// 官方矢量 Logo 元信息
#[allow(dead_code)]
pub struct LogoInfo {
    pub id: LogoId,
    pub label: &'static str,
    pub featured: bool,
    pub height_factor: f32,
    pub invert_black_on_dark: bool,
}

/// 全量 Logo 目录（默认优先展示尼康与 vivo 蔡司）
pub const LOGO_LIST: &[LogoInfo] = &[
    LogoInfo { id: LogoId::Auto, label: "自动识别", featured: true, height_factor: 0.34, invert_black_on_dark: false },
    LogoInfo { id: LogoId::NikonClassic, label: "Nikon 经典黄标", featured: true, height_factor: 0.44, invert_black_on_dark: false },
    LogoInfo { id: LogoId::NikonZ, label: "Nikon | Z 联标", featured: true, height_factor: 0.28, invert_black_on_dark: true },
    LogoInfo { id: LogoId::NikonZMark, label: "Nikon Z 徽章", featured: true, height_factor: 0.36, invert_black_on_dark: true },
    LogoInfo { id: LogoId::NikonMinimal, label: "Nikon 字标", featured: true, height_factor: 0.28, invert_black_on_dark: true },
    LogoInfo { id: LogoId::Nikkor, label: "NIKKOR 尼克尔", featured: true, height_factor: 0.24, invert_black_on_dark: true },
    LogoInfo { id: LogoId::Zeiss, label: "ZEISS 蓝标", featured: true, height_factor: 0.44, invert_black_on_dark: false },
    LogoInfo { id: LogoId::ZeissTStar, label: "ZEISS T*", featured: true, height_factor: 0.42, invert_black_on_dark: false },
    LogoInfo { id: LogoId::VivoZeiss, label: "vivo | ZEISS", featured: true, height_factor: 0.34, invert_black_on_dark: true },
    LogoInfo { id: LogoId::Vivo, label: "vivo 字标", featured: true, height_factor: 0.25, invert_black_on_dark: false },
    LogoInfo { id: LogoId::Leica, label: "Leica", featured: false, height_factor: 0.44, invert_black_on_dark: false },
    LogoInfo { id: LogoId::Sony, label: "SONY", featured: false, height_factor: 0.22, invert_black_on_dark: true },
    LogoInfo { id: LogoId::Canon, label: "Canon", featured: false, height_factor: 0.26, invert_black_on_dark: false },
    LogoInfo { id: LogoId::Fujifilm, label: "FUJIFILM", featured: false, height_factor: 0.23, invert_black_on_dark: true },
    LogoInfo { id: LogoId::Hasselblad, label: "HASSELBLAD", featured: false, height_factor: 0.17, invert_black_on_dark: true },
    LogoInfo { id: LogoId::Ricoh, label: "RICOH", featured: false, height_factor: 0.28, invert_black_on_dark: false },
    LogoInfo { id: LogoId::Apple, label: "Apple", featured: false, height_factor: 0.38, invert_black_on_dark: true },
    LogoInfo { id: LogoId::Custom, label: "自定义上传", featured: false, height_factor: 0.36, invert_black_on_dark: false },
    LogoInfo { id: LogoId::None, label: "无 Logo", featured: false, height_factor: 0.34, invert_black_on_dark: false },
];

/// 编译期静态内嵌 16 枚官方矢量 SVG（100% 离线零 IO）
pub fn embedded_svg(id: LogoId) -> Option<&'static str> {
    match id {
        LogoId::NikonClassic => Some(include_str!("../assets/logos/nikon-classic.svg")),
        LogoId::NikonZ => Some(include_str!("../assets/logos/nikon-z.svg")),
        LogoId::NikonZMark => Some(include_str!("../assets/logos/nikon-z-mark.svg")),
        LogoId::NikonMinimal => Some(include_str!("../assets/logos/nikon-wordmark.svg")),
        LogoId::Nikkor => Some(include_str!("../assets/logos/nikkor.svg")),
        LogoId::Zeiss => Some(include_str!("../assets/logos/zeiss.svg")),
        LogoId::ZeissTStar => Some(include_str!("../assets/logos/zeiss-tstar.svg")),
        LogoId::VivoZeiss => Some(include_str!("../assets/logos/vivo-zeiss.svg")),
        LogoId::Vivo => Some(include_str!("../assets/logos/vivo.svg")),
        LogoId::Leica => Some(include_str!("../assets/logos/leica.svg")),
        LogoId::Sony => Some(include_str!("../assets/logos/sony.svg")),
        LogoId::Canon => Some(include_str!("../assets/logos/canon.svg")),
        LogoId::Fujifilm => Some(include_str!("../assets/logos/fujifilm.svg")),
        LogoId::Hasselblad => Some(include_str!("../assets/logos/hasselblad.svg")),
        LogoId::Ricoh => Some(include_str!("../assets/logos/ricoh.svg")),
        LogoId::Apple => Some(include_str!("../assets/logos/apple.svg")),
        _ => None,
    }
}

pub fn logo_info(id: LogoId) -> &'static LogoInfo {
    LOGO_LIST.iter().find(|l| l.id == id).unwrap_or(&LOGO_LIST[0])
}

/// 按深浅底色与原色/单色模式适配官方 SVG 颜色
fn adapt_svg(raw: &str, id: LogoId, info: &LogoInfo, is_dark_bg: bool, tone: LogoTone) -> String {
    let mut svg = raw.to_string();
    let fg = if is_dark_bg { "#F2F3F7" } else { "#181A1F" };

    if tone == LogoTone::Monochrome {
        match id {
            LogoId::Zeiss | LogoId::ZeissTStar | LogoId::VivoZeiss => {
                let shield = if is_dark_bg { "#383B44" } else { "#262932" };
                svg = svg
                    .replace("#141E8C", shield)
                    .replace("#141e8c", shield)
                    .replace("#D51E24", fg)
                    .replace("#415fff", fg)
                    .replace("#111111", fg)
                    .replace("#9A9EA6", if is_dark_bg { "#666A74" } else { "#B2B6BE" });
            }
            LogoId::NikonClassic => {
                let box_fill = if is_dark_bg { "#2C2F36" } else { "#1A1C22" };
                svg = svg
                    .replace("fill=\"#FFE100\"", &format!("fill=\"{}\"", box_fill))
                    .replace("fill=\"#150301\"", "fill=\"#F4F5F7\"");
                for i in 1..=10 {
                    svg = svg.replace(&format!("fill=\"url(#gradient{:02})\"", i), "fill=\"none\"");
                }
            }
            LogoId::Leica => {
                let c = if is_dark_bg { "#363942" } else { "#23252C" };
                svg = svg.replace("#ed1c24", c);
            }
            _ => {
                svg = svg
                    .replace("rgb(55,53,53)", fg)
                    .replace("#000000", fg)
                    .replace("#111111", fg)
                    .replace("#150301", fg)
                    .replace("#415fff", fg)
                    .replace("#ed1a3a", fg)
                    .replace("#FFE100", fg)
                    .replace("#CC0000", fg)
                    .replace("#c00", fg)
                    .replace("#bc0024", fg);
            }
        }
        return svg;
    }

    // 官方原色模式：在深色底板上自动反白黑色字标，保留品牌标志色
    if is_dark_bg && info.invert_black_on_dark {
        svg = svg
            .replace("rgb(55,53,53)", fg)
            .replace("fill:#000000", &format!("fill:{}", fg))
            .replace("fill=\"#000000\"", &format!("fill=\"{}\"", fg))
            .replace("fill=\"#111111\"", &format!("fill=\"{}\"", fg))
            .replace("fill=\"#150301\"", &format!("fill=\"{}\"", fg))
            .replace("#9A9EA6", "#666A74");
    }

    svg
}

/// 将目标 Logo 按指定高度光栅化为抗锯齿 Pixmap
pub fn rasterize_logo(
    logo_id: LogoId,
    detected: LogoId,
    is_dark_bg: bool,
    tone: LogoTone,
    target_h: u32,
    custom_path: Option<&Path>,
) -> Option<(Pixmap, f32)> {
    let eff = if logo_id == LogoId::Auto { detected } else { logo_id };
    if eff == LogoId::None || eff == LogoId::Auto || target_h < 4 {
        return None;
    }

    let info = logo_info(eff);

    // 自定义图片 Logo（支持 SVG 或 PNG/JPEG）
    if eff == LogoId::Custom {
        let p = custom_path?;
        if p.extension().and_then(|s| s.to_str()).map(|s| s.eq_ignore_ascii_case("svg")).unwrap_or(false) {
            let raw = std::fs::read_to_string(p).ok()?;
            return render_svg_to_pixmap(&raw, target_h).map(|pm| (pm, info.height_factor));
        } else {
            let img = image::open(p).ok()?.to_rgba8();
            let (iw, ih) = img.dimensions();
            let ratio = iw as f32 / ih.max(1) as f32;
            let tw = ((target_h as f32 * ratio).round() as u32).max(1);
            let resized = crate::wechat::resize_lanczos3(&img, tw, target_h);
            let mut pm = Pixmap::new(tw, target_h)?;
            // 转 premultiplied alpha
            let dst = pm.data_mut();
            for (i, px) in resized.pixels().enumerate() {
                let a = px[3] as f32 / 255.0;
                dst[i * 4] = (px[0] as f32 * a) as u8;
                dst[i * 4 + 1] = (px[1] as f32 * a) as u8;
                dst[i * 4 + 2] = (px[2] as f32 * a) as u8;
                dst[i * 4 + 3] = px[3];
            }
            return Some((pm, info.height_factor));
        }
    }

    let raw = embedded_svg(eff)?;
    let adapted = adapt_svg(raw, eff, info, is_dark_bg, tone);
    let pm = render_svg_to_pixmap(&adapted, target_h)?;
    Some((pm, info.height_factor))
}

/// 预览界面用：按固定最大宽高渲染 Logo 缩略图（RGBA8）
pub fn render_logo_thumbnail(id: LogoId, max_w: u32, max_h: u32) -> Option<image::RgbaImage> {
    let raw = embedded_svg(id)?;
    let opt = resvg::usvg::Options::default();
    let tree = resvg::usvg::Tree::from_str(raw, &opt).ok()?;
    let size = tree.size();
    let sx = max_w as f32 / size.width().max(1.0);
    let sy = max_h as f32 / size.height().max(1.0);
    let scale = sx.min(sy);
    let w = (size.width() * scale).round().max(1.0) as u32;
    let h = (size.height() * scale).round().max(1.0) as u32;
    let mut pm = Pixmap::new(w, h)?;
    resvg::render(&tree, Transform::from_scale(scale, scale), &mut pm.as_mut());

    // unpremultiply 转标准 RGBA8 供 egui 纹理展示
    let mut rgba = vec![0u8; (w * h * 4) as usize];
    for (i, chunk) in pm.data().chunks_exact(4).enumerate() {
        let a = chunk[3];
        if a > 0 {
            let af = a as f32 / 255.0;
            rgba[i * 4] = (chunk[0] as f32 / af).min(255.0) as u8;
            rgba[i * 4 + 1] = (chunk[1] as f32 / af).min(255.0) as u8;
            rgba[i * 4 + 2] = (chunk[2] as f32 / af).min(255.0) as u8;
            rgba[i * 4 + 3] = a;
        }
    }
    image::RgbaImage::from_raw(w, h, rgba)
}

fn render_svg_to_pixmap(svg_str: &str, target_h: u32) -> Option<Pixmap> {
    let opt = resvg::usvg::Options::default();
    let tree = resvg::usvg::Tree::from_str(svg_str, &opt).ok()?;
    let size = tree.size();
    let scale = target_h as f32 / size.height().max(1.0);
    let w = (size.width() * scale).round().max(1.0) as u32;
    let mut pm = Pixmap::new(w, target_h)?;
    resvg::render(&tree, Transform::from_scale(scale, scale), &mut pm.as_mut());
    Some(pm)
}
