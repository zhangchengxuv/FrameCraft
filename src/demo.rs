use crate::analyzer::{analyze_tone, classify_aspect};
use crate::model::{ExifData, LogoId, PhotoItem};
use crate::wechat::resize_lanczos3;
use image::{Rgba, RgbaImage};
use std::sync::Arc;

fn lerp_u8(a: u8, b: u8, t: f32) -> u8 {
    (a as f32 + (b as f32 - a as f32) * t.clamp(0.0, 1.0)).round() as u8
}

/// 生成 4 张不同比例的内置示例图，启动即体验多画幅自适应与尼康/vivo 蔡司排版
pub fn create_demo_photos() -> Vec<PhotoItem> {
    let mut list = Vec::new();

    // 1. Nikon Z6 II · 3:2 夜景扫街
    let img1 = {
        let (w, h) = (1500u32, 1000u32);
        let mut img = RgbaImage::new(w, h);
        for y in 0..h {
            let t = y as f32 / h as f32;
            let (r, g, b) = if t < 0.65 {
                let k = t / 0.65;
                (lerp_u8(8, 26, k), lerp_u8(12, 36, k), lerp_u8(24, 58, k))
            } else {
                let k = (t - 0.65) / 0.35;
                (lerp_u8(20, 9, k), lerp_u8(24, 12, k), lerp_u8(34, 18, k))
            };
            for x in 0..w {
                img.put_pixel(x, y, Rgba([r, g, b, 255]));
            }
        }
        // 建筑剪影
        let blds = [(0.0, 0.36, 0.14), (0.14, 0.28, 0.12), (0.34, 0.22, 0.14), (0.64, 0.19, 0.13), (0.78, 0.30, 0.15)];
        for (bx, top, bw) in blds {
            for y in ((top * h as f32) as u32)..((0.66 * h as f32) as u32) {
                for x in ((bx * w as f32) as u32)..(((bx + bw) * w as f32) as u32).min(w) {
                    img.put_pixel(x, y, Rgba([10, 14, 26, 255]));
                }
            }
        }
        // 暖色与青色霓虹散景光晕
        let glows = [(0.28, 0.52, 200.0, [255.0, 168.0, 66.0]), (0.70, 0.46, 220.0, [48.0, 196.0, 218.0]), (0.52, 0.56, 150.0, [242.0, 92.0, 92.0])];
        for (gx, gy, rad, col) in glows {
            let cx = gx * w as f32;
            let cy = gy * h as f32;
            let y0 = (cy - rad).max(0.0) as u32;
            let y1 = (cy + rad).min(h as f32) as u32;
            let x0 = (cx - rad).max(0.0) as u32;
            let x1 = (cx + rad).min(w as f32) as u32;
            for y in y0..y1 {
                for x in x0..x1 {
                    let d = ((x as f32 - cx).powi(2) + (y as f32 - cy).powi(2)).sqrt();
                    if d < rad {
                        let a = (1.0 - d / rad).powi(2) * 0.45;
                        let px = img.get_pixel_mut(x, y);
                        px[0] = (px[0] as f32 * (1.0 - a) + col[0] * a).min(255.0) as u8;
                        px[1] = (px[1] as f32 * (1.0 - a) + col[1] * a).min(255.0) as u8;
                        px[2] = (px[2] as f32 * (1.0 - a) + col[2] * a).min(255.0) as u8;
                    }
                }
            }
        }
        img
    };
    list.push(wrap_photo(
        1,
        "DSC_8421_NikonZ6II_Night.jpg",
        img1,
        ExifData {
            make: "Nikon".into(),
            model: "Nikon Z6 II".into(),
            lens: "NIKKOR Z 50mm f/1.8 S".into(),
            focal_length: "50mm".into(),
            focal_length_35mm: "50mm".into(),
            aperture: "f/1.8".into(),
            shutter_speed: "1/125s".into(),
            iso: "ISO 1600".into(),
            exposure_bias: "-0.3 EV".into(),
            date_taken: "2026.11.24".into(),
            date_iso: Some("2026-11-24 21:18".into()),
            custom_title: "雨夜蓝调".into(),
            custom_subtitle: "SHANGHAI".into(),
        },
        LogoId::NikonZ,
    ));

    // 2. vivo X200 Pro mini · 3:4 暖光日常
    let img2 = {
        let (w, h) = (1080u32, 1440u32);
        let mut img = RgbaImage::new(w, h);
        for y in 0..h {
            let t = y as f32 / h as f32;
            for x in 0..w {
                let u = x as f32 / w as f32;
                let diag = ((t * 7.0 - u * 1.4).sin() * 0.5 + 0.5).powi(3) * 26.0;
                let (r, g, b) = if t < 0.72 {
                    let k = t / 0.72;
                    (
                        (lerp_u8(245, 218, k) as f32 + diag).min(255.0) as u8,
                        (lerp_u8(232, 192, k) as f32 + diag).min(255.0) as u8,
                        (lerp_u8(212, 158, k) as f32 + diag * 0.8).min(255.0) as u8,
                    )
                } else {
                    (124, 84, 52)
                };
                img.put_pixel(x, y, Rgba([r, g, b, 255]));
            }
        }
        // 简洁陶瓷花瓶剪影
        let (cx, cy) = (w as f32 * 0.52, h as f32 * 0.62);
        for y in (h / 3)..(h * 4 / 5) {
            for x in (w / 4)..(w * 3 / 4) {
                let dx = (x as f32 - cx) / (w as f32 * 0.13);
                let dy = (y as f32 - cy) / (h as f32 * 0.13);
                if dx * dx + dy * dy <= 1.0
                    || ((x as f32 - cx).abs() < w as f32 * 0.055 && y > (h as f32 * 0.43) as u32 && y < (h as f32 * 0.55) as u32)
                {
                    img.put_pixel(x, y, Rgba([246, 241, 233, 255]));
                }
            }
        }
        img
    };
    list.push(wrap_photo(
        2,
        "IMG_vivoX200Promini_WarmCafe.jpg",
        img2,
        ExifData {
            make: "vivo".into(),
            model: "vivo X200 Pro mini".into(),
            lens: "ZEISS Vario-Tessar".into(),
            focal_length: "23.0mm".into(),
            focal_length_35mm: "70mm".into(),
            aperture: "f/2.6".into(),
            shutter_speed: "1/320s".into(),
            iso: "ISO 64".into(),
            exposure_bias: "+0.3 EV".into(),
            date_taken: "2026.12.05".into(),
            date_iso: Some("2026-12-05 15:42".into()),
            custom_title: "午后暖光".into(),
            custom_subtitle: "ZEISS Natural Color".into(),
        },
        LogoId::ZeissTStar,
    ));

    // 3. Nikon Zf · 2.35:1 宽银幕黄昏
    let img3 = {
        let (w, h) = (1880u32, 800u32);
        let mut img = RgbaImage::new(w, h);
        for y in 0..h {
            let t = y as f32 / h as f32;
            let (r, g, b) = if t < 0.50 {
                let k = t / 0.50;
                (lerp_u8(27, 68, k), lerp_u8(40, 96, k), lerp_u8(56, 122, k))
            } else if t < 0.74 {
                let k = (t - 0.50) / 0.24;
                (lerp_u8(68, 238, k), lerp_u8(96, 186, k), lerp_u8(122, 138, k))
            } else {
                let k = (t - 0.74) / 0.26;
                (lerp_u8(32, 15, k), lerp_u8(46, 22, k), lerp_u8(60, 32, k))
            };
            for x in 0..w {
                img.put_pixel(x, y, Rgba([r, g, b, 255]));
            }
        }
        img
    };
    list.push(wrap_photo(
        3,
        "DSC_0912_NikonZf_Cinema235.jpg",
        img3,
        ExifData {
            make: "Nikon".into(),
            model: "Nikon Zf".into(),
            lens: "NIKKOR Z 40mm f/2 (SE)".into(),
            focal_length: "40mm".into(),
            focal_length_35mm: "40mm".into(),
            aperture: "f/2.8".into(),
            shutter_speed: "1/500s".into(),
            iso: "ISO 200".into(),
            exposure_bias: "0.0 EV".into(),
            date_taken: "2026.12.01".into(),
            date_iso: Some("2026-12-01 17:15".into()),
            custom_title: "海平面黄昏".into(),
            custom_subtitle: "XPAN CROP".into(),
        },
        LogoId::NikonClassic,
    ));

    // 4. vivo X200 Pro mini · 9:16 极简建筑
    let img4 = {
        let (w, h) = (900u32, 1600u32);
        let mut img = RgbaImage::new(w, h);
        for y in 0..h {
            let t = y as f32 / h as f32;
            let (r, g, b) = (lerp_u8(218, 238, t), lerp_u8(230, 234, t), lerp_u8(242, 228, t));
            for x in 0..w {
                let u = x as f32 / w as f32;
                let c = if t > 0.22 && u > 0.56 - (t - 0.22) * 0.40 {
                    if u < 0.63 - (t - 0.22) * 0.34 {
                        Rgba([158, 174, 192, 255])
                    } else {
                        Rgba([196, 208, 220, 255])
                    }
                } else {
                    Rgba([r, g, b, 255])
                };
                img.put_pixel(x, y, c);
            }
        }
        img
    };
    list.push(wrap_photo(
        4,
        "IMG_vivoX200Promini_9x16.jpg",
        img4,
        ExifData {
            make: "vivo".into(),
            model: "vivo X200 Pro mini".into(),
            lens: "ZEISS APO Telephoto".into(),
            focal_length: "15.0mm".into(),
            focal_length_35mm: "85mm".into(),
            aperture: "f/2.6".into(),
            shutter_speed: "1/1000s".into(),
            iso: "ISO 50".into(),
            exposure_bias: "-0.7 EV".into(),
            date_taken: "2026.12.10".into(),
            date_iso: Some("2026-12-10 17:50".into()),
            custom_title: "云端建筑".into(),
            custom_subtitle: "85mm Telephoto".into(),
        },
        LogoId::Zeiss,
    ));

    list
}

fn wrap_photo(id: u64, name: &str, full: RgbaImage, exif: ExifData, logo: LogoId) -> PhotoItem {
    let (w, h) = full.dimensions();
    let proxy = make_proxy(&full, 1180);
    let bucket = classify_aspect(w, h);
    let tone = analyze_tone(&proxy, bucket, &exif.make);
    PhotoItem {
        id,
        name: name.to_string(),
        path: None,
        full_image: Arc::new(full),
        proxy_image: Arc::new(proxy),
        width: w,
        height: h,
        aspect_bucket: bucket,
        exif,
        detected_logo: logo,
        tone,
        override_settings: None,
        is_demo: true,
    }
}

/// 生成预览代理图（长边上限 max_edge，保障拖拽滑块毫秒级响应）
pub fn make_proxy(src: &RgbaImage, max_edge: u32) -> RgbaImage {
    let (w, h) = src.dimensions();
    let long = w.max(h);
    if long <= max_edge {
        return src.clone();
    }
    let scale = max_edge as f32 / long as f32;
    let nw = (w as f32 * scale).round().max(1.0) as u32;
    let nh = (h as f32 * scale).round().max(1.0) as u32;
    resize_lanczos3(src, nw, nh)
}
