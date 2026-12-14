use crate::analyzer::{analyze_tone, classify_aspect};
use crate::model::{ExifData, LogoId, PhotoItem};
use crate::wechat::resize_lanczos3;
use image::RgbaImage;
use std::sync::Arc;

const DEMO_1_BYTES: &[u8] = include_bytes!("../assets/demos/demo_1_nikon_3x2.jpg");
const DEMO_2_BYTES: &[u8] = include_bytes!("../assets/demos/demo_2_vivo_3x4.jpg");
const DEMO_3_BYTES: &[u8] = include_bytes!("../assets/demos/demo_3_nikon_cinema.jpg");
const DEMO_4_BYTES: &[u8] = include_bytes!("../assets/demos/demo_4_vivo_9x16.jpg");

fn decode_embedded(bytes: &[u8], fallback_w: u32, fallback_h: u32) -> RgbaImage {
    image::load_from_memory(bytes)
        .map(|im| im.to_rgba8())
        .unwrap_or_else(|_| RgbaImage::new(fallback_w, fallback_h))
}

/// 加载 4 张内置实拍示例照（涵盖 3:2 / 3:4 / 2.35:1 / 9:16，适配尼康与 vivo 蔡司）
pub fn create_demo_photos() -> Vec<PhotoItem> {
    vec![
        // 1. Nikon Z6 II · 3:2 暮色红岩风光
        wrap_photo(
            1,
            "DSC_8421_NikonZ6II_RedRock.jpg",
            decode_embedded(DEMO_1_BYTES, 1500, 1000),
            ExifData {
                make: "Nikon".into(),
                model: "Nikon Z6 II".into(),
                lens: "NIKKOR Z 24-70mm f/2.8 S".into(),
                focal_length: "50mm".into(),
                focal_length_35mm: "50mm".into(),
                aperture: "f/5.6".into(),
                shutter_speed: "1/160s".into(),
                iso: "ISO 100".into(),
                exposure_bias: "-0.3 EV".into(),
                date_taken: "2026.11.24".into(),
                date_iso: Some("2026-11-24 18:06".into()),
                custom_title: "暮色红岩".into(),
                custom_subtitle: "UTAH · GOLDEN HOUR".into(),
            },
            LogoId::NikonZ,
        ),
        // 2. vivo X200 Pro mini · 3:4 爱琴海拱门光影
        wrap_photo(
            2,
            "IMG_vivoX200Promini_Santorini.jpg",
            decode_embedded(DEMO_2_BYTES, 1080, 1440),
            ExifData {
                make: "vivo".into(),
                model: "vivo X200 Pro mini".into(),
                lens: "ZEISS Vario-Tessar".into(),
                focal_length: "23.0mm".into(),
                focal_length_35mm: "85mm".into(),
                aperture: "f/2.6".into(),
                shutter_speed: "1/640s".into(),
                iso: "ISO 50".into(),
                exposure_bias: "+0.0 EV".into(),
                date_taken: "2026.12.05".into(),
                date_iso: Some("2026-12-05 15:42".into()),
                custom_title: "爱琴海拱门".into(),
                custom_subtitle: "ZEISS Natural Color".into(),
            },
            LogoId::ZeissTStar,
        ),
        // 3. Nikon Zf · 2.35:1 宽银幕日照雪峰
        wrap_photo(
            3,
            "DSC_0912_NikonZf_AlpineGlow.jpg",
            decode_embedded(DEMO_3_BYTES, 1680, 715),
            ExifData {
                make: "Nikon".into(),
                model: "Nikon Zf".into(),
                lens: "NIKKOR Z 40mm f/2 (SE)".into(),
                focal_length: "40mm".into(),
                focal_length_35mm: "40mm".into(),
                aperture: "f/4.0".into(),
                shutter_speed: "1/250s".into(),
                iso: "ISO 200".into(),
                exposure_bias: "0.0 EV".into(),
                date_taken: "2026.12.01".into(),
                date_iso: Some("2026-12-01 17:15".into()),
                custom_title: "日照雪峰".into(),
                custom_subtitle: "XPAN CROP".into(),
            },
            LogoId::NikonClassic,
        ),
        // 4. vivo X200 Pro mini · 9:16 现代几何建筑
        wrap_photo(
            4,
            "IMG_vivoX200Promini_Elbphilharmonie.jpg",
            decode_embedded(DEMO_4_BYTES, 900, 1600),
            ExifData {
                make: "vivo".into(),
                model: "vivo X200 Pro mini".into(),
                lens: "ZEISS APO Telephoto".into(),
                focal_length: "15.0mm".into(),
                focal_length_35mm: "23mm".into(),
                aperture: "f/1.57".into(),
                shutter_speed: "1/1250s".into(),
                iso: "ISO 50".into(),
                exposure_bias: "-0.3 EV".into(),
                date_taken: "2026.12.10".into(),
                date_iso: Some("2026-12-10 14:20".into()),
                custom_title: "易北几何".into(),
                custom_subtitle: "HAMBURG · 23mm".into(),
            },
            LogoId::Zeiss,
        ),
    ]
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
