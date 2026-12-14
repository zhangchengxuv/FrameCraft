use crate::model::{DateFormat, ExifData, LogoId};
use exif::{In, Reader, Tag, Value};
use std::fs::File;
use std::io::BufReader;
use std::path::Path;

/// 规范化机身名称（适配尼康 Z 系列与 vivo X200 Pro mini 等内部代号）
pub fn normalize_camera_model(make_raw: &str, model_raw: &str) -> (String, String) {
    let make = make_raw.trim();
    let model = model_raw.trim();
    if make.is_empty() && model.is_empty() {
        return (String::new(), String::new());
    }

    let upper = model.to_uppercase();
    // vivo X 系列内部型号映射
    let vivo_mapped = match upper.as_str() {
        "V2415A" | "V2415" => Some("vivo X200 Pro mini"),
        "V2405A" | "V2405DA" => Some("vivo X200 Pro"),
        "V2402A" => Some("vivo X200"),
        "V2419A" => Some("vivo X200s"),
        "V2454A" => Some("vivo X200 Ultra"),
        "V2366GA" => Some("vivo X100 Ultra"),
        "V2324A" => Some("vivo X100 Pro"),
        "V2309A" => Some("vivo X100"),
        _ => None,
    };
    if let Some(m) = vivo_mapped {
        return ("vivo".to_string(), m.to_string());
    }

    // 尼康常见机身美化
    let nikon_mapped = match upper.as_str() {
        "NIKON Z 6_2" => Some("Nikon Z6 II"),
        "NIKON Z 6_3" => Some("Nikon Z6 III"),
        "NIKON Z 7_2" => Some("Nikon Z7 II"),
        "NIKON Z 50_2" => Some("Nikon Z50 II"),
        "NIKON Z 5_2" => Some("Nikon Z5 II"),
        "NIKON Z 8" => Some("Nikon Z8"),
        "NIKON Z 9" => Some("Nikon Z9"),
        "NIKON Z 6" => Some("Nikon Z6"),
        "NIKON Z 7" => Some("Nikon Z7"),
        "NIKON Z 5" => Some("Nikon Z5"),
        "NIKON Z 50" => Some("Nikon Z50"),
        "NIKON Z 30" => Some("Nikon Z30"),
        "NIKON Z F" => Some("Nikon Zf"),
        "NIKON Z FC" => Some("Nikon Zfc"),
        "NIKON D850" => Some("Nikon D850"),
        _ => None,
    };
    if let Some(m) = nikon_mapped {
        return ("Nikon".to_string(), m.to_string());
    }

    let lower_make = make.to_lowercase();
    let lower_model = model.to_lowercase();
    if lower_make.contains("nikon") || lower_model.contains("nikon") {
        let mut pretty = model
            .replace("NIKON CORPORATION", "")
            .replace("NIKON", "Nikon")
            .replace("_2", " II")
            .replace("_3", " III")
            .trim()
            .to_string();
        if !pretty.to_lowercase().starts_with("nikon") {
            pretty = format!("Nikon {}", pretty);
        }
        return ("Nikon".to_string(), pretty);
    }

    if lower_make.contains("vivo") || lower_model.contains("vivo") {
        let pretty = if lower_model.starts_with("vivo") {
            model.to_string()
        } else {
            format!("vivo {}", model)
        };
        return ("vivo".to_string(), pretty);
    }

    let short_make = make
        .replace("CORPORATION", "")
        .replace("INC.", "")
        .replace("CO., LTD.", "")
        .trim()
        .to_string();

    let final_model = if !short_make.is_empty()
        && !model.is_empty()
        && !lower_model.starts_with(&short_make.to_lowercase())
    {
        format!("{} {}", short_make, model)
    } else {
        model.to_string()
    };

    (short_make, final_model)
}

/// 清理镜头型号字符串
fn normalize_lens(raw: &str, make: &str) -> String {
    let clean = raw.replace('\0', "").trim().to_string();
    if clean.is_empty() {
        return clean;
    }
    let lower = clean.to_lowercase();
    if (make.eq_ignore_ascii_case("vivo") || lower.contains("v2415"))
        && (lower.contains("back camera") || lower.contains("rear camera"))
    {
        return "ZEISS Vario-Tessar".to_string();
    }
    clean
}

/// 按 EXIF 自动识别对应的官方品牌 Logo
pub fn detect_brand_logo(make: &str, model: &str, lens: &str) -> LogoId {
    let s = format!("{} {} {}", make, model, lens).to_lowercase();
    if s.contains("nikon") {
        if s.contains("nikkor z") || s.contains(" z") || s.contains("zf") || s.contains("zfc") {
            return LogoId::NikonZ;
        }
        return LogoId::NikonClassic;
    }
    if s.contains("vivo") || s.contains("v2415") || s.contains("v2405") {
        return LogoId::Zeiss;
    }
    if s.contains("zeiss") {
        return LogoId::ZeissTStar;
    }
    if s.contains("leica") {
        return LogoId::Leica;
    }
    if s.contains("sony") || s.contains("ilce") {
        return LogoId::Sony;
    }
    if s.contains("canon") || s.contains("eos") {
        return LogoId::Canon;
    }
    if s.contains("fuji") {
        return LogoId::Fujifilm;
    }
    if s.contains("hasselblad") {
        return LogoId::Hasselblad;
    }
    if s.contains("ricoh") || s.contains(" gr ") {
        return LogoId::Ricoh;
    }
    if s.contains("apple") || s.contains("iphone") {
        return LogoId::Apple;
    }
    LogoId::None
}

/// 格式化拍摄日期
pub fn format_date_str(date_iso: Option<&str>, fallback: &str, fmt: DateFormat) -> String {
    let Some(iso) = date_iso else {
        return fallback.to_string();
    };
    let parts: Vec<&str> = iso.split(['-', ':', ' ']).collect();
    if parts.len() < 3 {
        return fallback.to_string();
    }
    let (y, m, d) = (parts[0], parts[1], parts[2]);
    match fmt {
        DateFormat::Dot => format!("{}.{}.{}", y, m, d),
        DateFormat::DashTime => {
            if parts.len() >= 5 {
                format!("{}-{}-{} {}:{}", y, m, d, parts[3], parts[4])
            } else {
                format!("{}-{}-{}", y, m, d)
            }
        }
        DateFormat::English => {
            let months = [
                "JAN", "FEB", "MAR", "APR", "MAY", "JUN", "JUL", "AUG", "SEP", "OCT", "NOV", "DEC",
            ];
            let idx = m.parse::<usize>().unwrap_or(1).saturating_sub(1).min(11);
            format!("{} {}, {}", months[idx], d, y)
        }
    }
}

fn read_ascii(exif: &exif::Exif, tag: Tag) -> String {
    let Some(field) = exif.get_field(tag, In::PRIMARY) else {
        return String::new();
    };
    if let Value::Ascii(ref vec) = field.value {
        if let Some(first) = vec.first() {
            return String::from_utf8_lossy(first)
                .trim_matches('\0')
                .trim()
                .to_string();
        }
    }
    field.display_value().to_string().trim_matches('"').to_string()
}

fn read_rational_f64(exif: &exif::Exif, tag: Tag) -> Option<f64> {
    let field = exif.get_field(tag, In::PRIMARY)?;
    match field.value {
        Value::Rational(ref v) if !v.is_empty() && v[0].denom != 0 => {
            Some(v[0].num as f64 / v[0].denom as f64)
        }
        Value::SRational(ref v) if !v.is_empty() && v[0].denom != 0 => {
            Some(v[0].num as f64 / v[0].denom as f64)
        }
        Value::Short(ref v) if !v.is_empty() => Some(v[0] as f64),
        Value::Long(ref v) if !v.is_empty() => Some(v[0] as f64),
        _ => None,
    }
}

/// 解析本地图片 EXIF 信息（毫秒级零拷贝读取）
pub fn parse_exif_from_path(path: &Path) -> (ExifData, LogoId) {
    let file = match File::open(path) {
        Ok(f) => f,
        Err(_) => return (ExifData::default(), LogoId::None),
    };
    let mut reader = BufReader::new(file);
    let exif = match Reader::new().read_from_container(&mut reader) {
        Ok(e) => e,
        Err(_) => return (ExifData::default(), LogoId::None),
    };

    let make_raw = read_ascii(&exif, Tag::Make);
    let model_raw = read_ascii(&exif, Tag::Model);
    let lens_raw = read_ascii(&exif, Tag::LensModel);

    let (make, model) = normalize_camera_model(&make_raw, &model_raw);
    let lens = normalize_lens(&lens_raw, &make);

    let focal_length = read_rational_f64(&exif, Tag::FocalLength)
        .filter(|&v| v > 0.0)
        .map(|v| {
            if v < 10.0 {
                format!("{:.1}mm", v)
            } else {
                format!("{}mm", v.round() as u32)
            }
        })
        .unwrap_or_default();

    let focal_length_35mm = read_rational_f64(&exif, Tag::FocalLengthIn35mmFilm)
        .filter(|&v| v > 0.0)
        .map(|v| format!("{}mm", v.round() as u32))
        .unwrap_or_default();

    let aperture = read_rational_f64(&exif, Tag::FNumber)
        .filter(|&v| v > 0.0)
        .map(|v| {
            let r = (v * 10.0).round() / 10.0;
            format!("f/{:.1}", r)
        })
        .unwrap_or_default();

    let shutter_speed = read_rational_f64(&exif, Tag::ExposureTime)
        .filter(|&v| v > 0.0)
        .map(|v| {
            if v >= 1.0 {
                if (v - v.round()).abs() < 0.05 {
                    format!("{}s", v.round() as u32)
                } else {
                    format!("{:.1}s", v)
                }
            } else {
                let denom = (1.0 / v).round().max(1.0) as u32;
                format!("1/{}s", denom)
            }
        })
        .unwrap_or_default();

    let iso = read_rational_f64(&exif, Tag::PhotographicSensitivity)
        .filter(|&v| v > 0.0)
        .map(|v| format!("ISO {}", v.round() as u32))
        .unwrap_or_default();

    let exposure_bias = read_rational_f64(&exif, Tag::ExposureBiasValue)
        .map(|v| {
            let r = (v * 10.0).round() / 10.0;
            if r.abs() < 0.05 {
                "0.0 EV".to_string()
            } else if r > 0.0 {
                format!("+{:.1} EV", r)
            } else {
                format!("{:.1} EV", r)
            }
        })
        .unwrap_or_default();

    let dt_raw = read_ascii(&exif, Tag::DateTimeOriginal);
    let dt_clean = if dt_raw.len() >= 10 {
        let mut s = dt_raw.replace('\0', "");
        if s.len() >= 10 {
            let prefix = s[..10].replace(':', "-");
            let rest = if s.len() >= 16 { &s[11..16] } else { "" };
            s = if rest.is_empty() {
                prefix
            } else {
                format!("{} {}", prefix, rest)
            };
        }
        Some(s)
    } else {
        None
    };

    let date_taken = format_date_str(dt_clean.as_deref(), "", DateFormat::Dot);
    let detected = detect_brand_logo(&make, &model, &lens);

    (
        ExifData {
            make,
            model,
            lens,
            focal_length,
            focal_length_35mm,
            aperture,
            shutter_speed,
            iso,
            exposure_bias,
            date_taken,
            date_iso: dt_clean,
            custom_title: String::new(),
            custom_subtitle: String::new(),
        },
        detected,
    )
}
