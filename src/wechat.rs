use crate::model::{ExportFormat, WeChatConfig, WeChatMode};
use fast_image_resize::images::Image as FirImage;
use fast_image_resize::{FilterType, PixelType, ResizeAlg, ResizeOptions, Resizer};
use image::codecs::jpeg::JpegEncoder;
use image::{DynamicImage, ImageEncoder, Rgba, RgbaImage};
use std::io::Cursor;

/// 导出结果摘要（供界面反馈尺寸、体积与防压缩状态）
#[derive(Debug, Clone)]
pub struct ExportSummary {
    pub width: u32,
    pub height: u32,
    pub bytes: usize,
    pub final_quality: Option<u8>,
    pub note: String,
}

/// 高品质 SIMD Lanczos3 缩放（比常规缩图更锐利）
pub fn resize_lanczos3(src: &RgbaImage, dst_w: u32, dst_h: u32) -> RgbaImage {
    let (sw, sh) = src.dimensions();
    if sw == dst_w && sh == dst_h {
        return src.clone();
    }
    let src_view = match FirImage::from_vec_u8(sw, sh, src.as_raw().clone(), PixelType::U8x4) {
        Ok(v) => v,
        Err(_) => return image::imageops::resize(src, dst_w, dst_h, image::imageops::FilterType::Lanczos3),
    };
    let mut dst_img = FirImage::new(dst_w, dst_h, PixelType::U8x4);
    let mut resizer = Resizer::new();
    let opts = ResizeOptions::new().resize_alg(ResizeAlg::Convolution(FilterType::Lanczos3));
    if resizer.resize(&src_view, &mut dst_img, &opts).is_ok() {
        if let Some(buf) = RgbaImage::from_raw(dst_w, dst_h, dst_img.into_vec()) {
            return buf;
        }
    }
    image::imageops::resize(src, dst_w, dst_h, image::imageops::FilterType::Lanczos3)
}

/// 轻度 USM 屏幕锐化补偿，抵消缩图与朋友圈渲染发肉感
fn apply_screen_sharpen(img: &mut RgbaImage, amount: f32) {
    if amount <= 0.01 {
        return;
    }
    let (w, h) = img.dimensions();
    if w < 4 || h < 4 {
        return;
    }
    let src = img.clone();
    let strength = amount * 0.72; // 限制上限避免过锐白边
    for y in 1..(h - 1) {
        for x in 1..(w - 1) {
            let c = src.get_pixel(x, y);
            let l = src.get_pixel(x - 1, y);
            let r = src.get_pixel(x + 1, y);
            let u = src.get_pixel(x, y - 1);
            let d = src.get_pixel(x, y + 1);
            let mut out = [0u8; 4];
            for ch in 0..3 {
                let blur = (l[ch] as f32 + r[ch] as f32 + u[ch] as f32 + d[ch] as f32) * 0.25;
                let diff = c[ch] as f32 - blur;
                let val = (c[ch] as f32 + diff * strength).clamp(0.0, 255.0);
                out[ch] = val as u8;
            }
            out[3] = c[3];
            img.put_pixel(x, y, Rgba(out));
        }
    }
}

/// 将横图上下补纯黑边，伪装成 1:2.05 竖长图（朋友圈大图黑底隐形，保留更高横向分辨率）
fn pad_landscape_to_fake_vertical(src: &RgbaImage) -> RgbaImage {
    let (w, h) = src.dimensions();
    // 目标宽度最高 2160px（长边 4428px < 4524px 微信长图安全线）
    let target_w = w.min(2160);
    let scaled_h = ((h as f64 * target_w as f64) / w.max(1) as f64).round() as u32;
    let target_h = ((target_w as f64 * 2.05).round() as u32).clamp(scaled_h, 4480);

    let resized = resize_lanczos3(src, target_w, scaled_h);
    if target_h <= scaled_h {
        return resized;
    }

    let mut canvas = RgbaImage::from_pixel(target_w, target_h, Rgba([0, 0, 0, 255]));
    let offset_y = (target_h - scaled_h) / 2;
    image::imageops::overlay(&mut canvas, &resized, 0, offset_y as i64);
    canvas
}

fn encode_jpeg_rgb(rgb: &image::RgbImage, quality: u8) -> Result<Vec<u8>, String> {
    let mut buf = Cursor::new(Vec::with_capacity(256 * 1024));
    let mut enc = JpegEncoder::new_with_quality(&mut buf, quality);
    enc.encode(
        rgb.as_raw(),
        rgb.width(),
        rgb.height(),
        image::ExtendedColorType::Rgb8,
    )
    .map_err(|e| format!("JPEG 编码失败: {}", e))?;
    Ok(buf.into_inner())
}

/// 二分法精准寻找不超过 target_bytes 的最高画质 JPEG（范围 68..=94）
fn encode_jpeg_under_limit(rgb: &image::RgbImage, target_bytes: usize) -> Result<(Vec<u8>, u8), String> {
    let high_try = encode_jpeg_rgb(rgb, 92)?;
    if high_try.len() <= target_bytes {
        return Ok((high_try, 92));
    }

    let mut lo: u8 = 68;
    let mut hi: u8 = 91;
    let mut best_buf = encode_jpeg_rgb(rgb, lo)?;
    let mut best_q = lo;

    while lo <= hi {
        let mid = lo + (hi - lo) / 2;
        let data = encode_jpeg_rgb(rgb, mid)?;
        if data.len() <= target_bytes {
            best_buf = data;
            best_q = mid;
            if mid == 255 {
                break;
            }
            lo = mid + 1;
        } else {
            if mid == 0 {
                break;
            }
            hi = mid - 1;
        }
    }

    Ok((best_buf, best_q))
}

/// 按朋友圈防压缩或原图配置编码最终输出字节流
pub fn encode_for_export(img: &RgbaImage, cfg: &WeChatConfig) -> Result<(Vec<u8>, ExportSummary), String> {
    let (w, h) = img.dimensions();

    match cfg.mode {
        WeChatMode::Off => {
            if cfg.format == ExportFormat::Png {
                let mut buf = Cursor::new(Vec::new());
                image::codecs::png::PngEncoder::new(&mut buf)
                    .write_image(img.as_raw(), w, h, image::ExtendedColorType::Rgba8)
                    .map_err(|e| format!("PNG 编码失败: {}", e))?;
                let bytes = buf.into_inner();
                let len = bytes.len();
                Ok((
                    bytes,
                    ExportSummary {
                        width: w,
                        height: h,
                        bytes: len,
                        final_quality: None,
                        note: "原图无损 PNG".to_string(),
                    },
                ))
            } else {
                let rgb = DynamicImage::ImageRgba8(img.clone()).to_rgb8();
                let bytes = encode_jpeg_rgb(&rgb, cfg.jpeg_quality)?;
                let len = bytes.len();
                Ok((
                    bytes,
                    ExportSummary {
                        width: w,
                        height: h,
                        bytes: len,
                        final_quality: Some(cfg.jpeg_quality),
                        note: format!("原图 JPEG Q{}", cfg.jpeg_quality),
                    },
                ))
            }
        }

        WeChatMode::Standard1080 => {
            // 微信规则：常规画幅短边 ≤ 1080px，长宽比 ≥ 2:1 的长图则长边 ≤ 4524px
            let short = w.min(h);
            let long = w.max(h);
            let aspect = long as f64 / short.max(1) as f64;

            let (tw, th) = if aspect >= 2.0 && long > 4524 {
                let scale = 4524.0 / long as f64;
                ((w as f64 * scale).round() as u32, (h as f64 * scale).round() as u32)
            } else if aspect < 2.0 && short > 1080 {
                let scale = 1080.0 / short as f64;
                ((w as f64 * scale).round() as u32, (h as f64 * scale).round() as u32)
            } else {
                (w, h)
            };

            let mut processed = resize_lanczos3(img, tw.max(1), th.max(1));
            if tw < w || th < h {
                apply_screen_sharpen(&mut processed, cfg.sharpen_amount);
            }
            let rgb = DynamicImage::ImageRgba8(processed).to_rgb8();
            let target_bytes = (cfg.target_kb as usize) * 1024;
            let (bytes, q) = encode_jpeg_under_limit(&rgb, target_bytes)?;
            let len = bytes.len();
            Ok((
                bytes,
                ExportSummary {
                    width: tw,
                    height: th,
                    bytes: len,
                    final_quality: Some(q),
                    note: format!("朋友圈防压 · 短边≤1080 · Q{}", q),
                },
            ))
        }

        WeChatMode::Long2x1 => {
            // 2:1 长图高像素上限：长边 ≤ 4524，短边 ≤ 2262
            let short = w.min(h);
            let long = w.max(h);
            let scale_long = if long > 4524 { 4524.0 / long as f64 } else { 1.0 };
            let scale_short = if short > 2262 { 2262.0 / short as f64 } else { 1.0 };
            let scale = scale_long.min(scale_short);
            let tw = ((w as f64 * scale).round() as u32).max(1);
            let th = ((h as f64 * scale).round() as u32).max(1);

            let mut processed = resize_lanczos3(img, tw, th);
            if scale < 0.99 {
                apply_screen_sharpen(&mut processed, cfg.sharpen_amount);
            }
            let rgb = DynamicImage::ImageRgba8(processed).to_rgb8();
            let target_bytes = (cfg.target_kb.max(700) as usize) * 1024;
            let (bytes, q) = encode_jpeg_under_limit(&rgb, target_bytes)?;
            let len = bytes.len();
            Ok((
                bytes,
                ExportSummary {
                    width: tw,
                    height: th,
                    bytes: len,
                    final_quality: Some(q),
                    note: format!("2:1 长图高像素 · Q{}", q),
                },
            ))
        }

        WeChatMode::LandscapeBlackBar2x1 => {
            // 横图上下补纯黑边伪装 1:2.05 竖图，突破横图 1080 限制
            let mut processed = if w >= h {
                pad_landscape_to_fake_vertical(img)
            } else {
                // 本身已是竖图，则走标准 1080 缩放
                let short = w.min(h);
                if short > 1080 {
                    let scale = 1080.0 / short as f64;
                    resize_lanczos3(
                        img,
                        (w as f64 * scale).round() as u32,
                        (h as f64 * scale).round() as u32,
                    )
                } else {
                    img.clone()
                }
            };
            apply_screen_sharpen(&mut processed, cfg.sharpen_amount);
            let (tw, th) = processed.dimensions();
            let rgb = DynamicImage::ImageRgba8(processed).to_rgb8();
            let target_bytes = (cfg.target_kb.max(650) as usize) * 1024;
            let (bytes, q) = encode_jpeg_under_limit(&rgb, target_bytes)?;
            let len = bytes.len();
            Ok((
                bytes,
                ExportSummary {
                    width: tw,
                    height: th,
                    bytes: len,
                    final_quality: Some(q),
                    note: format!("横图黑边伪装 1:2.05 · Q{}", q),
                },
            ))
        }
    }
}
