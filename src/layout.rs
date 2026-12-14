use crate::model::{
    AspectBucket, BgMode, BorderDensity, Composition, FrameSettings, FrameStyle, TargetAspect,
    ToneProfile,
};

#[derive(Debug, Clone, Copy)]
pub struct ResolvedColors {
    pub bg: [u8; 3],
    pub text: [u8; 3],
    pub muted: [u8; 3],
    pub accent: [u8; 3],
    pub is_dark: bool,
    pub stroke: [u8; 4],
    pub rule: [u8; 4],
}

#[derive(Debug, Clone, Copy)]
pub struct RectF {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub r: f32,
}

#[allow(dead_code)]
#[derive(Debug, Clone)]
pub struct ComputedLayout {
    pub canvas_w: u32,
    pub canvas_h: u32,
    pub photo_x: f32,
    pub photo_y: f32,
    pub photo_w: f32,
    pub photo_h: f32,
    pub margin_top: f32,
    pub margin_left: f32,
    pub margin_right: f32,
    pub margin_bottom: f32,
    pub footer_x: f32,
    pub footer_y: f32,
    pub footer_w: f32,
    pub footer_h: f32,
    pub outer_frame_w: f32,
    pub glass_rect: Option<RectF>,
    pub header_rect: Option<RectF>,
    pub is_side_spine: bool,
    pub spine_x: f32,
    pub spine_y: f32,
    pub spine_w: f32,
    pub spine_h: f32,
    pub effective_comp: Composition,
    pub adaptation_note: Option<String>,
    pub optical_unit: f32,
    pub photo_radius_px: f32,
    pub stroke_w: f32,
}

pub fn rgb_lum(c: [u8; 3]) -> f32 {
    0.2126 * c[0] as f32 + 0.7152 * c[1] as f32 + 0.0722 * c[2] as f32
}

/// 根据底色策略与画面影调计算协调配色
pub fn resolve_colors(s: &FrameSettings, tone: &ToneProfile) -> ResolvedColors {
    if matches!(s.frame_style, FrameStyle::AmbientBlur | FrameStyle::GlassCard) {
        let dark = s.blur_brightness < 0.88;
        return ResolvedColors {
            bg: s.bg_color,
            text: if dark { [248, 250, 252] } else { [20, 22, 27] },
            muted: if dark { [200, 206, 216] } else { [92, 96, 104] },
            accent: s.accent_color,
            is_dark: dark,
            stroke: if dark { [255, 255, 255, 42] } else { [0, 0, 0, 22] },
            rule: if dark { [255, 255, 255, 52] } else { [0, 0, 0, 34] },
        };
    }

    if s.frame_style == FrameStyle::OverlayGlass {
        return ResolvedColors {
            bg: [18, 19, 24],
            text: [248, 250, 252],
            muted: [204, 210, 220],
            accent: s.accent_color,
            is_dark: true,
            stroke: [255, 255, 255, 56],
            rule: [255, 255, 255, 56],
        };
    }

    let (bg, text, muted) = match s.bg_mode {
        BgMode::Preset => (s.bg_color, s.text_color, s.muted_color),
        BgMode::AutoLuminance => {
            if tone.edge_luminance < 95.0 || tone.avg_luminance < 84.0 {
                ([16, 17, 20], [234, 236, 239], [138, 143, 155])
            } else {
                ([248, 247, 244], [23, 25, 30], [112, 117, 128])
            }
        }
        BgMode::AutoTint => {
            if tone.edge_luminance < 88.0 || tone.avg_luminance < 80.0 {
                (tone.harmonized_dark, [236, 238, 242], [154, 160, 170])
            } else {
                (tone.harmonized_light, [26, 29, 35], [108, 114, 124])
            }
        }
        BgMode::Custom => {
            let dark = rgb_lum(s.bg_color) < 128.0;
            if dark {
                (s.bg_color, [241, 242, 246], [156, 160, 170])
            } else {
                (s.bg_color, [22, 24, 29], [114, 118, 128])
            }
        }
    };

    let is_dark = rgb_lum(bg) < 128.0;
    ResolvedColors {
        bg,
        text,
        muted,
        accent: s.accent_color,
        is_dark,
        stroke: if is_dark { [255, 255, 255, 30] } else { [0, 0, 0, 22] },
        rule: if is_dark { [255, 255, 255, 40] } else { [24, 24, 27, 34] },
    }
}

/// 光学几何均值 + 5 类画幅自适应布局计算
pub fn compute_layout(
    photo_w: u32,
    photo_h: u32,
    bucket: AspectBucket,
    s: &FrameSettings,
    has_footer: bool,
) -> ComputedLayout {
    let pw = photo_w as f32;
    let ph = photo_h as f32;
    let geo_mean = (pw * ph).sqrt();
    let short_edge = pw.min(ph);

    // 纯水印模式：零边框，严格保留原图尺寸
    if !s.frame_enabled {
        return ComputedLayout {
            canvas_w: photo_w,
            canvas_h: photo_h,
            photo_x: 0.0,
            photo_y: 0.0,
            photo_w: pw,
            photo_h: ph,
            margin_top: 0.0,
            margin_left: 0.0,
            margin_right: 0.0,
            margin_bottom: 0.0,
            footer_x: 0.0,
            footer_y: ph,
            footer_w: pw,
            footer_h: 0.0,
            outer_frame_w: 0.0,
            glass_rect: None,
            header_rect: None,
            is_side_spine: false,
            spine_x: pw,
            spine_y: 0.0,
            spine_w: 0.0,
            spine_h: ph,
            effective_comp: s.composition,
            adaptation_note: Some("纯水印模式：保持原图尺寸".to_string()),
            optical_unit: (geo_mean * 0.09).min(pw * 0.145),
            photo_radius_px: 0.0,
            stroke_w: 1.0,
        };
    }

    let mut side_f = 1.0f32;
    let mut top_f = 1.0f32;
    let mut footer_f = 1.0f32;
    let mut eff_comp = s.composition;
    let mut note: Option<String> = None;

    let mut is_side_spine = s.frame_style == FrameStyle::GallerySide;
    if is_side_spine && s.auto_adapt_aspect && bucket == AspectBucket::Tall {
        is_side_spine = false;
        eff_comp = Composition::Centered;
        note = Some("竖屏自适应：侧栏转为底栏居中".to_string());
    }

    if s.auto_adapt_aspect && note.is_none() {
        match bucket {
            AspectBucket::Panoramic => {
                side_f = if matches!(s.frame_style, FrameStyle::MuseumMat | FrameStyle::GalleryFrame) {
                    0.66
                } else {
                    0.44
                };
                top_f = 0.86;
                footer_f = 0.78;
                if eff_comp == Composition::Centered {
                    eff_comp = Composition::MinimalLine;
                    note = Some("宽银幕自适应：收敛侧边并切单行底栏".to_string());
                } else {
                    note = Some("宽银幕自适应：收敛侧边与底栏高度".to_string());
                }
            }
            AspectBucket::Landscape => {}
            AspectBucket::Square => {
                side_f = 1.04;
                top_f = 1.04;
                footer_f = 0.96;
            }
            AspectBucket::Portrait => {
                side_f = 0.84;
                top_f = 0.92;
                footer_f = 0.94;
                note = Some("竖构图自适应：收窄左右边距".to_string());
            }
            AspectBucket::Tall => {
                side_f = 0.56;
                top_f = 0.76;
                footer_f = 0.88;
                if matches!(eff_comp, Composition::Split | Composition::Editorial) {
                    eff_comp = Composition::Centered;
                    note = Some("修长竖屏自适应：切换居中双行防拥挤".to_string());
                } else {
                    note = Some("修长竖屏自适应：收窄侧边与底栏".to_string());
                }
            }
        }
    }

    let density_ratio = match s.density {
        BorderDensity::Minimal => 0.028,
        BorderDensity::Balanced => 0.052,
        BorderDensity::Gallery => 0.088,
        BorderDensity::Exhibition => 0.132,
    };
    let base_margin = geo_mean * density_ratio * s.border_scale;
    let raw_footer = (geo_mean * 0.105).min((short_edge * 0.132).max(geo_mean * 0.082))
        * s.footer_scale
        * footer_f;

    let footer_h = if has_footer && !is_side_spine {
        let mul = match eff_comp {
            Composition::MinimalLine => 0.78,
            Composition::Centered => 1.14,
            Composition::PaletteCard => 1.12,
            _ => 1.0,
        };
        (raw_footer * mul).round()
    } else {
        0.0
    };

    let mut m_top = 0.0f32;
    let mut m_left = 0.0f32;
    let mut m_right = 0.0f32;
    let mut m_bottom = 0.0f32;
    let mut spine_w = 0.0f32;
    let mut outer_frame_w = 0.0f32;
    let mut header_h = 0.0f32;

    match s.frame_style {
        FrameStyle::BottomBar => {
            if !has_footer {
                m_bottom = base_margin.round();
            }
        }
        FrameStyle::FourSided => {
            m_left = (base_margin * side_f).round();
            m_right = m_left;
            m_top = (base_margin * top_f).round();
            m_bottom = if has_footer {
                (m_top * if s.optical_bottom_weight { 0.30 } else { 0.14 }).round()
            } else {
                (m_top * if s.optical_bottom_weight { 1.25 } else { 1.0 }).round()
            };
        }
        FrameStyle::MuseumMat => {
            let mat = (base_margin * 1.48).max(geo_mean * 0.082 * s.border_scale);
            m_left = (mat * side_f).round();
            m_right = m_left;
            m_top = (mat * top_f * 0.96).round();
            m_bottom = if has_footer {
                (mat * if s.optical_bottom_weight { 0.56 } else { 0.28 }).round()
            } else {
                (mat * if s.optical_bottom_weight { 1.38 } else { 1.0 }).round()
            };
        }
        FrameStyle::GalleryFrame => {
            outer_frame_w = (geo_mean * 0.022 * s.border_scale).round().max(10.0);
            let inner = (base_margin * 1.15).max(geo_mean * 0.068 * s.border_scale);
            m_left = outer_frame_w + (inner * side_f).round();
            m_right = m_left;
            m_top = outer_frame_w + (inner * top_f * 0.96).round();
            m_bottom = outer_frame_w
                + if has_footer {
                    (inner * if s.optical_bottom_weight { 0.42 } else { 0.20 }).round()
                } else {
                    (inner * if s.optical_bottom_weight { 1.28 } else { 1.0 }).round()
                };
        }
        FrameStyle::GlassCard => {
            let outer = (base_margin * 1.05).max(geo_mean * 0.056 * s.border_scale);
            let card_pad = (geo_mean * 0.024 * s.border_scale).round();
            m_left = (outer * side_f).round() + card_pad;
            m_right = m_left;
            m_top = (outer * top_f).round() + card_pad;
            m_bottom = (outer * top_f).round()
                + if has_footer {
                    (card_pad * 0.6).round()
                } else {
                    card_pad
                };
        }
        FrameStyle::AmbientBlur => {
            let pad = (base_margin * 1.34).max(geo_mean * 0.07 * s.border_scale);
            m_left = (pad * side_f).round();
            m_right = m_left;
            m_top = (pad * top_f).round();
            m_bottom = if has_footer {
                (pad * if s.optical_bottom_weight { 0.44 } else { 0.22 }).round()
            } else {
                (pad * 1.15).round()
            };
        }
        FrameStyle::MagazineCover => {
            let ms = ((base_margin * 1.05).max(geo_mean * 0.05 * s.border_scale) * side_f).round();
            header_h = ((geo_mean * 0.052).max(raw_footer * 0.56) * top_f).round();
            m_left = ms;
            m_right = ms;
            m_top = (ms * 0.55).round() + header_h;
            m_bottom = if has_footer { (ms * 0.42).round() } else { ms };
        }
        FrameStyle::CinemaLetterbox => {
            let bar = footer_h.max((ph * 0.13 * s.border_scale).round());
            m_top = bar;
            m_bottom = if has_footer {
                ((bar - footer_h) * 0.5).max(0.0).round()
            } else {
                bar
            };
        }
        FrameStyle::PolaroidPrint => {
            let sp = ((base_margin * 0.95).max(geo_mean * 0.045 * s.border_scale) * side_f).round();
            m_left = sp;
            m_right = sp;
            m_top = (sp * 1.08).round();
            m_bottom = if has_footer {
                (sp * if s.optical_bottom_weight { 0.78 } else { 0.44 }).round()
            } else {
                (sp * 2.8).round()
            };
        }
        FrameStyle::FilmRebate => {
            let top_r = ((geo_mean * 0.056).max(base_margin * 0.95) * s.border_scale).round();
            let side_r = ((geo_mean * 0.036).max(base_margin * 0.62) * side_f).round();
            m_top = top_r;
            m_left = side_r;
            m_right = side_r;
            m_bottom = if has_footer { (top_r * 0.28).round() } else { top_r };
        }
        FrameStyle::GallerySide => {
            let pad = (base_margin * 1.05).max(geo_mean * 0.055 * s.border_scale);
            m_top = (pad * top_f).round();
            m_left = (pad * side_f).round();
            if is_side_spine {
                spine_w = if has_footer {
                    ((geo_mean * 0.115).max(pad * 1.8) * s.footer_scale).round()
                } else {
                    0.0
                };
                m_right = (pad * 0.65).round() + spine_w;
                m_bottom = m_top;
            } else {
                m_right = m_left;
                m_bottom = if has_footer { (pad * 0.35).round() } else { pad.round() };
            }
        }
        FrameStyle::EditorialOffset => {
            let base = (base_margin * 1.28).max(geo_mean * 0.068 * s.border_scale);
            m_top = (base * 1.22 * top_f).round();
            m_left = (base * 1.38 * side_f).round();
            m_right = (base * 0.78 * side_f).round();
            m_bottom = if has_footer {
                (base * if s.optical_bottom_weight { 0.62 } else { 0.35 }).round()
            } else {
                (base * 1.45).round()
            };
        }
        FrameStyle::PostageStamp => {
            let sp = (base_margin * 1.35).max(geo_mean * 0.072 * s.border_scale);
            outer_frame_w = (geo_mean * 0.024).round().max(12.0);
            m_left = outer_frame_w + (sp * side_f).round();
            m_right = m_left;
            m_top = outer_frame_w + (sp * top_f * 0.95).round();
            m_bottom = outer_frame_w
                + if has_footer {
                    (sp * 0.42).round()
                } else {
                    (sp * 1.1).round()
                };
        }
        FrameStyle::ViewfinderHud => {
            let ht = ((geo_mean * 0.055).max(base_margin * 0.92) * s.border_scale).round();
            let hs = ((geo_mean * 0.038).max(base_margin * 0.65) * side_f).round();
            m_top = ht;
            m_left = hs;
            m_right = hs;
            m_bottom = if has_footer { (ht * 0.35).round() } else { ht };
        }
        FrameStyle::NatGeoPortal => {
            outer_frame_w = (geo_mean * 0.025 * s.border_scale).round().max(12.0);
            let pad = (base_margin * 1.15).max(geo_mean * 0.062 * s.border_scale);
            m_left = (pad * side_f).round();
            m_right = m_left;
            m_top = (pad * top_f).round();
            m_bottom = if has_footer {
                (pad * 0.40).round()
            } else {
                (pad * 1.1).round()
            };
        }
        FrameStyle::OverlayGlass => {}
    }

    let is_overlay = s.frame_style == FrameStyle::OverlayGlass;
    let mut cw = pw + m_left + m_right;
    let mut ch = if is_overlay {
        ph
    } else {
        ph + m_top + footer_h + m_bottom
    };

    // 目标社交画幅补边
    if s.target_aspect != TargetAspect::Original && !is_overlay {
        let tr = match s.target_aspect {
            TargetAspect::R3x4 => 3.0 / 4.0,
            TargetAspect::R4x5 => 4.0 / 5.0,
            TargetAspect::R1x1 => 1.0,
            TargetAspect::R16x9 => 16.0 / 9.0,
            TargetAspect::Original => cw / ch.max(1.0),
        };
        let cur = cw / ch.max(1.0);
        if cur < tr {
            let dw = (ch * tr).round();
            let extra = dw - cw;
            m_left += (extra * 0.5).floor();
            m_right += extra - (extra * 0.5).floor();
            cw = dw;
        } else if cur > tr {
            let dh = (cw / tr).round();
            let extra = dh - ch;
            let top_add = (extra * if s.optical_bottom_weight { 0.44 } else { 0.5 }).floor();
            m_top += top_add;
            m_bottom += extra - top_add;
            ch = dh;
        }
    }

    let photo_x = m_left;
    let photo_y = m_top;
    let is_bleed = m_left < pw * 0.015;
    let h_inset = if is_bleed {
        (pw * 0.045).min(geo_mean * 0.045).round()
    } else {
        0.0
    };

    let mut footer_x = photo_x + h_inset;
    let mut footer_w = (pw - h_inset * 2.0).max(80.0);
    let mut footer_y = photo_y + ph;
    let mut eff_footer_h = footer_h;
    let mut glass_rect = None;

    if s.frame_style == FrameStyle::GlassCard {
        let card_pad = (geo_mean * 0.024 * s.border_scale).round();
        let gx = (photo_x - card_pad).max(6.0);
        let gy = (photo_y - card_pad).max(6.0);
        let gw = pw + card_pad * 2.0;
        let gh = ph + card_pad + footer_h + (card_pad * 0.55).round();
        let gr = ((s.photo_radius / 1000.0) * geo_mean + card_pad * 0.65).max(12.0);
        glass_rect = Some(RectF { x: gx, y: gy, w: gw, h: gh, r: gr });
        footer_x = photo_x + (card_pad * 0.2).round();
        footer_w = (pw - card_pad * 0.4).max(80.0);
        footer_y = photo_y + ph + (card_pad * 0.25).round();
    } else if s.frame_style == FrameStyle::OverlayGlass && has_footer {
        let pm = (short_edge * 0.032).round();
        let px = (geo_mean * 0.032).round();
        let ph_pill = (footer_h * 0.9).min(short_edge * 0.125).round();
        let gx = pm;
        let gw = (pw - pm * 2.0).max(100.0);
        let gy = ph - pm - ph_pill;
        glass_rect = Some(RectF { x: gx, y: gy, w: gw, h: ph_pill, r: (ph_pill * 0.22).round() });
        footer_x = gx + px;
        footer_w = (gw - px * 2.0).max(60.0);
        footer_y = gy;
        eff_footer_h = ph_pill;
    } else if s.frame_style == FrameStyle::CinemaLetterbox && has_footer {
        let total_bot = ch - (photo_y + ph);
        footer_y = photo_y + ph + ((total_bot - footer_h) * 0.5).round();
    } else if matches!(
        s.frame_style,
        FrameStyle::MuseumMat
            | FrameStyle::GalleryFrame
            | FrameStyle::AmbientBlur
            | FrameStyle::EditorialOffset
    ) {
        footer_y = photo_y + ph + ((m_bottom - outer_frame_w) * 0.22).round();
    }

    let header_rect = if s.frame_style == FrameStyle::MagazineCover && header_h > 0.0 {
        Some(RectF {
            x: photo_x,
            y: (photo_y - header_h).max(6.0),
            w: pw,
            h: header_h,
            r: 0.0,
        })
    } else {
        None
    };

    let optical_unit = (if is_side_spine {
        spine_w * 0.85
    } else if eff_footer_h > 0.0 {
        eff_footer_h
    } else {
        geo_mean * 0.09
    })
    .min(pw * 0.145);

    ComputedLayout {
        canvas_w: cw.round().max(1.0) as u32,
        canvas_h: ch.round().max(1.0) as u32,
        photo_x,
        photo_y,
        photo_w: pw,
        photo_h: ph,
        margin_top: m_top,
        margin_left: m_left,
        margin_right: m_right,
        margin_bottom: m_bottom,
        footer_x,
        footer_y,
        footer_w,
        footer_h: eff_footer_h,
        outer_frame_w,
        glass_rect,
        header_rect,
        is_side_spine,
        spine_x: photo_x + pw,
        spine_y: photo_y,
        spine_w,
        spine_h: ph,
        effective_comp: eff_comp,
        adaptation_note: note,
        optical_unit,
        photo_radius_px: ((s.photo_radius / 1000.0) * geo_mean).round(),
        stroke_w: (geo_mean * 0.00095).round().max(1.0),
    }
}
