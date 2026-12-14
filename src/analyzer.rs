use crate::model::{AspectBucket, ToneProfile};
use image::RgbaImage;
use std::collections::HashMap;

/// 按宽高比划分为 5 种画幅分类
pub fn classify_aspect(w: u32, h: u32) -> AspectBucket {
    let r = w as f32 / h.max(1) as f32;
    if r >= 1.95 {
        AspectBucket::Panoramic
    } else if r >= 1.18 {
        AspectBucket::Landscape
    } else if r >= 0.85 {
        AspectBucket::Square
    } else if r >= 0.62 {
        AspectBucket::Portrait
    } else {
        AspectBucket::Tall
    }
}

/// 格式化常见摄影比例标签
pub fn format_ratio_label(w: u32, h: u32) -> String {
    let ratio = w as f32 / h.max(1) as f32;
    let known: &[(f32, &str)] = &[
        (2.39, "2.39:1"),
        (2.35, "2.35:1"),
        (2.70, "65:24"),
        (21.0 / 9.0, "21:9"),
        (16.0 / 9.0, "16:9"),
        (3.0 / 2.0, "3:2"),
        (4.0 / 3.0, "4:3"),
        (5.0 / 4.0, "5:4"),
        (1.0, "1:1"),
        (4.0 / 5.0, "4:5"),
        (3.0 / 4.0, "3:4"),
        (2.0 / 3.0, "2:3"),
        (9.0 / 16.0, "9:16"),
        (1.0 / 2.05, "1:2.05"),
    ];
    let mut best = known[0];
    let mut min_diff = f32::MAX;
    for &item in known {
        let d = (ratio - item.0).abs();
        if d < min_diff {
            min_diff = d;
            best = item;
        }
    }
    if min_diff < 0.065 {
        best.1.to_string()
    } else if ratio >= 1.0 {
        format!("{:.2}:1", ratio)
    } else {
        format!("1:{:.2}", 1.0 / ratio)
    }
}

pub fn describe_aspect(bucket: AspectBucket, w: u32, h: u32) -> String {
    let r = format_ratio_label(w, h);
    let prefix = match bucket {
        AspectBucket::Panoramic => "宽银幕",
        AspectBucket::Landscape => "横构图",
        AspectBucket::Square => "方画幅",
        AspectBucket::Portrait => "竖构图",
        AspectBucket::Tall => "修长竖屏",
    };
    format!("{} {}", prefix, r)
}

fn rgb_to_hsl(r: f32, g: f32, b: f32) -> (f32, f32, f32) {
    let (rn, gn, bn) = (r / 255.0, g / 255.0, b / 255.0);
    let max = rn.max(gn).max(bn);
    let min = rn.min(gn).min(bn);
    let l = (max + min) * 0.5;
    if (max - min).abs() < 1e-5 {
        return (0.0, 0.0, l);
    }
    let d = max - min;
    let s = if l > 0.5 {
        d / (2.0 - max - min)
    } else {
        d / (max + min)
    };
    let mut h = if (max - rn).abs() < 1e-5 {
        (gn - bn) / d + if gn < bn { 6.0 } else { 0.0 }
    } else if (max - gn).abs() < 1e-5 {
        (bn - rn) / d + 2.0
    } else {
        (rn - gn) / d + 4.0
    };
    h /= 6.0;
    (h * 360.0, s, l)
}

fn hsl_to_rgb(h: f32, s: f32, l: f32) -> [u8; 3] {
    let hn = ((h % 360.0) + 360.0) % 360.0 / 360.0;
    let q = if l < 0.5 {
        l * (1.0 + s)
    } else {
        l + s - l * s
    };
    let p = 2.0 * l - q;
    let hue2rgb = |mut t: f32| -> f32 {
        if t < 0.0 {
            t += 1.0;
        }
        if t > 1.0 {
            t -= 1.0;
        }
        if t < 1.0 / 6.0 {
            p + (q - p) * 6.0 * t
        } else if t < 0.5 {
            q
        } else if t < 2.0 / 3.0 {
            p + (q - p) * (2.0 / 3.0 - t) * 6.0
        } else {
            p
        }
    };
    let (r, g, b) = if s <= 1e-4 {
        (l, l, l)
    } else {
        (hue2rgb(hn + 1.0 / 3.0), hue2rgb(hn), hue2rgb(hn - 1.0 / 3.0))
    };
    [
        (r * 255.0).clamp(0.0, 255.0) as u8,
        (g * 255.0).clamp(0.0, 255.0) as u8,
        (b * 255.0).clamp(0.0, 255.0) as u8,
    ]
}

fn color_dist(a: [f32; 3], b: [f32; 3]) -> f32 {
    let dr = a[0] - b[0];
    let dg = a[1] - b[1];
    let db = a[2] - b[2];
    (dr * dr * 0.3 + dg * dg * 0.59 + db * db * 0.11).sqrt()
}

/// 快速分析照片影调、边缘亮度与 5 色主色卡
pub fn analyze_tone(img: &RgbaImage, bucket: AspectBucket, make: &str) -> ToneProfile {
    let (w, h) = img.dimensions();
    let step_x = (w / 72).max(1);
    let step_y = (h / 72).max(1);

    let mut total_lum = 0.0f64;
    let mut edge_lum = 0.0f64;
    let mut edge_cnt = 0u64;
    let mut total_sat = 0.0f64;
    let mut total_warm = 0.0f64;
    let mut sum_r = 0.0f64;
    let mut sum_g = 0.0f64;
    let mut sum_b = 0.0f64;
    let mut count = 0u64;

    let mut buckets: HashMap<u16, (u64, f64, f64, f64, f64)> = HashMap::new();

    let edge_x = (w / 14).max(4);
    let edge_y = (h / 14).max(4);

    for y in (0..h).step_by(step_y as usize) {
        for x in (0..w).step_by(step_x as usize) {
            let p = img.get_pixel(x, y);
            let (r, g, b) = (p[0] as f32, p[1] as f32, p[2] as f32);
            let lum = 0.2126 * r + 0.7152 * g + 0.0722 * b;
            total_lum += lum as f64;
            sum_r += r as f64;
            sum_g += g as f64;
            sum_b += b as f64;
            count += 1;

            if x < edge_x || x >= w.saturating_sub(edge_x) || y < edge_y || y >= h.saturating_sub(edge_y) {
                edge_lum += lum as f64;
                edge_cnt += 1;
            }

            let (_, s, _) = rgb_to_hsl(r, g, b);
            total_sat += s as f64;
            total_warm += ((r - b) / 255.0) as f64;

            let key = ((p[0] as u16 / 52) * 25) + ((p[1] as u16 / 52) * 5) + (p[2] as u16 / 52);
            let e = buckets.entry(key).or_insert((0, 0.0, 0.0, 0.0, 0.0));
            e.0 += 1;
            e.1 += r as f64;
            e.2 += g as f64;
            e.3 += b as f64;
            e.4 += s as f64;
        }
    }

    let n = count.max(1) as f64;
    let avg_lum = (total_lum / n) as f32;
    let avg_edge = (edge_lum / edge_cnt.max(1) as f64) as f32;
    let sat = (total_sat / n) as f32;
    let warmth = ((total_warm / n) as f32 * 2.2).clamp(-1.0, 1.0);

    let mut cands: Vec<([f32; 3], f32, f32)> = buckets
        .into_values()
        .map(|(c, r, g, b, s)| {
            let rgb = [(r / c as f64) as f32, (g / c as f64) as f32, (b / c as f64) as f32];
            let avg_s = (s / c as f64) as f32;
            let lum = 0.2126 * rgb[0] + 0.7152 * rgb[1] + 0.0722 * rgb[2];
            let score = c as f32 * (1.0 + avg_s * 1.4);
            (rgb, lum, score)
        })
        .collect();
    cands.sort_by(|a, b| b.2.partial_cmp(&a.2).unwrap_or(std::cmp::Ordering::Equal));

    let mut picked: Vec<([f32; 3], f32)> = Vec::new();
    for min_d in [36.0f32, 22.0, 10.0, 0.0] {
        for &(rgb, lum, _) in &cands {
            if picked.len() >= 5 {
                break;
            }
            if picked.iter().all(|(p, _)| color_dist(*p, rgb) >= min_d) {
                picked.push((rgb, lum));
            }
        }
        if picked.len() >= 5 {
            break;
        }
    }
    picked.sort_by(|a, b| a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal));
    let palette_swatches: Vec<[u8; 3]> = picked
        .into_iter()
        .map(|(rgb, _)| [rgb[0] as u8, rgb[1] as u8, rgb[2] as u8])
        .collect();

    let (avg_h, avg_s, _) = rgb_to_hsl((sum_r / n) as f32, (sum_g / n) as f32, (sum_b / n) as f32);
    let subtle_s = (avg_s * 0.34).clamp(0.035, 0.15);
    let harmonized_light = hsl_to_rgb(avg_h, subtle_s, 0.945);
    let harmonized_dark = hsl_to_rgb(avg_h, (subtle_s * 1.2).min(0.18), 0.09);

    let (mood_tag, recommended_preset) = if bucket == AspectBucket::Panoramic {
        ("宽银幕", "cinema-scope")
    } else if avg_lum < 82.0 || (avg_lum < 102.0 && avg_edge < 75.0) {
        ("暗调夜景", "nocturne-dark")
    } else if sat > 0.38 && warmth > 0.14 {
        ("暖色光影", "chromatic-palette")
    } else if avg_lum > 175.0 && sat < 0.24 {
        ("高调极简", "minimal-tinted")
    } else if warmth > 0.08 && (105.0..=180.0).contains(&avg_lum) {
        ("温润人文", "museum-mat")
    } else if make.eq_ignore_ascii_case("nikon") {
        ("尼康纪实", "nikon-heritage")
    } else {
        ("均衡自然", "zeiss-pure")
    };

    ToneProfile {
        avg_luminance: avg_lum,
        edge_luminance: avg_edge,
        warmth,
        saturation: sat,
        palette_swatches,
        harmonized_light,
        harmonized_dark,
        mood_tag: mood_tag.to_string(),
        recommended_preset: recommended_preset.to_string(),
    }
}
