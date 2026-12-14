use crate::model::{
    BgMode, BorderDensity, Composition, DecorationStyle, FontTheme, FrameSettings, FrameStyle,
    LogoTone, SeparatorStyle, WatermarkPos, WatermarkStyle,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PresetGroup {
    All,
    Brand,
    Gallery,
    Modern,
    Editorial,
    Film,
}

pub struct BorderPreset {
    pub id: &'static str,
    pub name: &'static str,
    pub tag: &'static str,
    pub group: PresetGroup,
    pub swatch: [[u8; 3]; 3],
    pub apply: fn(&mut FrameSettings),
}

/// 22 套艺术边框预设（全部统一默认官方原色 Logo）
pub fn all_border_presets() -> Vec<BorderPreset> {
    vec![
        BorderPreset {
            id: "zeiss-pure",
            name: "蔡司人文",
            tag: "日间 / vivo",
            group: PresetGroup::Brand,
            swatch: [[248, 247, 244], [23, 25, 30], [20, 30, 140]],
            apply: |s| {
                s.frame_style = FrameStyle::FourSided;
                s.composition = Composition::Split;
                s.density = BorderDensity::Minimal;
                s.border_scale = 0.96;
                s.footer_scale = 1.0;
                s.optical_bottom_weight = true;
                s.inner_stroke = true;
                s.photo_radius = 0.0;
                s.photo_shadow = 0.08;
                s.paper_grain = 0.16;
                s.decoration = DecorationStyle::FooterRule;
                s.mat_bevel = false;
                s.show_palette_dots = false;
                s.bg_mode = BgMode::Preset;
                s.bg_color = [248, 247, 244];
                s.text_color = [23, 25, 30];
                s.muted_color = [112, 117, 128];
                s.accent_color = [20, 30, 140];
                s.accent_bar = false;
                s.font_theme = FontTheme::ModernSans;
                s.letter_spacing = 0.03;
                s.separator = SeparatorStyle::Dot;
                s.uppercase_specs = false;
                s.logo_tone = LogoTone::Brand;
            },
        },
        BorderPreset {
            id: "nikon-heritage",
            name: "尼康工坊",
            tag: "纪实 / Nikon Z",
            group: PresetGroup::Brand,
            swatch: [[247, 246, 242], [21, 22, 25], [235, 204, 0]],
            apply: |s| {
                s.frame_style = FrameStyle::FourSided;
                s.composition = Composition::Split;
                s.density = BorderDensity::Balanced;
                s.border_scale = 0.94;
                s.footer_scale = 1.02;
                s.optical_bottom_weight = true;
                s.inner_stroke = true;
                s.photo_radius = 0.0;
                s.photo_shadow = 0.06;
                s.paper_grain = 0.18;
                s.decoration = DecorationStyle::ViewfinderMarks;
                s.mat_bevel = false;
                s.show_palette_dots = false;
                s.bg_mode = BgMode::Preset;
                s.bg_color = [247, 246, 242];
                s.text_color = [21, 22, 25];
                s.muted_color = [102, 107, 117];
                s.accent_color = [232, 201, 0];
                s.accent_bar = true;
                s.font_theme = FontTheme::TechMono;
                s.letter_spacing = 0.04;
                s.separator = SeparatorStyle::Pipe;
                s.uppercase_specs = false;
                s.logo_tone = LogoTone::Brand;
            },
        },
        BorderPreset {
            id: "exhibition-frame",
            name: "画廊实框",
            tag: "黑框 / 影展",
            group: PresetGroup::Gallery,
            swatch: [[25, 26, 30], [244, 241, 234], [140, 122, 98]],
            apply: |s| {
                s.frame_style = FrameStyle::GalleryFrame;
                s.composition = Composition::Centered;
                s.density = BorderDensity::Gallery;
                s.border_scale = 1.0;
                s.footer_scale = 1.04;
                s.optical_bottom_weight = true;
                s.inner_stroke = true;
                s.photo_radius = 0.0;
                s.photo_shadow = 0.10;
                s.paper_grain = 0.28;
                s.decoration = DecorationStyle::None;
                s.mat_bevel = true;
                s.show_palette_dots = false;
                s.bg_mode = BgMode::Preset;
                s.bg_color = [244, 241, 234];
                s.text_color = [29, 27, 24];
                s.muted_color = [117, 109, 98];
                s.accent_color = [25, 26, 30];
                s.accent_bar = false;
                s.font_theme = FontTheme::GallerySerif;
                s.letter_spacing = 0.05;
                s.separator = SeparatorStyle::Dot;
                s.uppercase_specs = false;
                s.logo_tone = LogoTone::Brand;
            },
        },
        BorderPreset {
            id: "museum-mat",
            name: "画廊典藏",
            tag: "无酸纸 / 建筑",
            group: PresetGroup::Gallery,
            swatch: [[243, 239, 230], [30, 27, 24], [140, 122, 98]],
            apply: |s| {
                s.frame_style = FrameStyle::MuseumMat;
                s.composition = Composition::Centered;
                s.density = BorderDensity::Gallery;
                s.border_scale = 1.04;
                s.footer_scale = 1.06;
                s.optical_bottom_weight = true;
                s.inner_stroke = true;
                s.photo_radius = 0.0;
                s.photo_shadow = 0.16;
                s.paper_grain = 0.30;
                s.decoration = DecorationStyle::DoubleMat;
                s.mat_bevel = true;
                s.show_palette_dots = false;
                s.bg_mode = BgMode::Preset;
                s.bg_color = [243, 239, 230];
                s.text_color = [30, 27, 24];
                s.muted_color = [117, 108, 96];
                s.accent_color = [140, 122, 98];
                s.accent_bar = false;
                s.font_theme = FontTheme::GallerySerif;
                s.letter_spacing = 0.06;
                s.separator = SeparatorStyle::Dot;
                s.uppercase_specs = false;
                s.logo_tone = LogoTone::Brand;
            },
        },
        BorderPreset {
            id: "frosted-glass",
            name: "液态玻璃",
            tag: "毛玻璃 / 现代",
            group: PresetGroup::Modern,
            swatch: [[38, 41, 52], [250, 250, 252], [96, 165, 250]],
            apply: |s| {
                s.frame_style = FrameStyle::GlassCard;
                s.composition = Composition::Split;
                s.density = BorderDensity::Gallery;
                s.border_scale = 1.0;
                s.footer_scale = 1.02;
                s.optical_bottom_weight = true;
                s.inner_stroke = true;
                s.photo_radius = 12.0;
                s.photo_shadow = 0.50;
                s.paper_grain = 0.05;
                s.decoration = DecorationStyle::None;
                s.mat_bevel = false;
                s.show_palette_dots = false;
                s.bg_mode = BgMode::Preset;
                s.bg_color = [24, 26, 32];
                s.text_color = [249, 250, 251];
                s.muted_color = [195, 200, 210];
                s.accent_color = [147, 197, 253];
                s.blur_radius = 60.0;
                s.blur_brightness = 0.65;
                s.accent_bar = false;
                s.font_theme = FontTheme::ModernSans;
                s.letter_spacing = 0.03;
                s.separator = SeparatorStyle::Dot;
                s.uppercase_specs = false;
                s.logo_tone = LogoTone::Brand;
            },
        },
        BorderPreset {
            id: "ambient-blur",
            name: "高斯光韵",
            tag: "弥散 / 氛围",
            group: PresetGroup::Modern,
            swatch: [[43, 38, 50], [255, 255, 255], [220, 175, 110]],
            apply: |s| {
                s.frame_style = FrameStyle::AmbientBlur;
                s.composition = Composition::Centered;
                s.density = BorderDensity::Gallery;
                s.border_scale = 1.0;
                s.footer_scale = 1.0;
                s.optical_bottom_weight = true;
                s.inner_stroke = true;
                s.photo_radius = 10.0;
                s.photo_shadow = 0.60;
                s.paper_grain = 0.06;
                s.decoration = DecorationStyle::None;
                s.mat_bevel = false;
                s.show_palette_dots = false;
                s.bg_mode = BgMode::Preset;
                s.bg_color = [24, 25, 29];
                s.text_color = [249, 250, 251];
                s.muted_color = [195, 200, 210];
                s.blur_radius = 58.0;
                s.blur_brightness = 0.66;
                s.accent_bar = false;
                s.font_theme = FontTheme::ModernSans;
                s.letter_spacing = 0.04;
                s.separator = SeparatorStyle::Dot;
                s.uppercase_specs = false;
                s.logo_tone = LogoTone::Brand;
            },
        },
        BorderPreset {
            id: "chromatic-palette",
            name: "色彩色卡",
            tag: "5色圆点 / 设计",
            group: PresetGroup::Gallery,
            swatch: [[248, 247, 244], [26, 28, 32], [217, 119, 87]],
            apply: |s| {
                s.frame_style = FrameStyle::FourSided;
                s.composition = Composition::PaletteCard;
                s.density = BorderDensity::Gallery;
                s.border_scale = 0.96;
                s.footer_scale = 1.08;
                s.optical_bottom_weight = true;
                s.inner_stroke = true;
                s.photo_radius = 0.0;
                s.photo_shadow = 0.12;
                s.paper_grain = 0.20;
                s.decoration = DecorationStyle::FooterRule;
                s.mat_bevel = false;
                s.show_palette_dots = true;
                s.bg_mode = BgMode::Preset;
                s.bg_color = [248, 247, 244];
                s.text_color = [26, 28, 32];
                s.muted_color = [115, 120, 130];
                s.accent_color = [217, 119, 87];
                s.accent_bar = false;
                s.font_theme = FontTheme::ModernSans;
                s.letter_spacing = 0.04;
                s.separator = SeparatorStyle::Dot;
                s.uppercase_specs = false;
                s.logo_tone = LogoTone::Brand;
            },
        },
        BorderPreset {
            id: "minimal-tinted",
            name: "莫兰迪同色",
            tag: "极简 / 同色卡纸",
            group: PresetGroup::Gallery,
            swatch: [[235, 238, 240], [30, 34, 41], [100, 116, 139]],
            apply: |s| {
                s.frame_style = FrameStyle::FourSided;
                s.composition = Composition::MinimalLine;
                s.density = BorderDensity::Balanced;
                s.border_scale = 0.94;
                s.footer_scale = 0.90;
                s.optical_bottom_weight = true;
                s.inner_stroke = true;
                s.photo_radius = 0.0;
                s.photo_shadow = 0.08;
                s.paper_grain = 0.18;
                s.decoration = DecorationStyle::OuterKeyline;
                s.mat_bevel = false;
                s.show_palette_dots = true;
                s.bg_mode = BgMode::AutoTint;
                s.bg_color = [240, 241, 243];
                s.text_color = [26, 29, 35];
                s.muted_color = [105, 112, 125];
                s.accent_bar = false;
                s.font_theme = FontTheme::ModernSans;
                s.letter_spacing = 0.04;
                s.separator = SeparatorStyle::Space;
                s.uppercase_specs = false;
                s.logo_tone = LogoTone::Brand;
            },
        },
        BorderPreset {
            id: "magazine-spread",
            name: "画报杂志",
            tag: "刊头 / 人像",
            group: PresetGroup::Editorial,
            swatch: [[250, 249, 246], [22, 22, 22], [156, 130, 99]],
            apply: |s| {
                s.frame_style = FrameStyle::MagazineCover;
                s.composition = Composition::Editorial;
                s.density = BorderDensity::Balanced;
                s.border_scale = 0.98;
                s.footer_scale = 1.04;
                s.optical_bottom_weight = true;
                s.inner_stroke = true;
                s.photo_radius = 0.0;
                s.photo_shadow = 0.06;
                s.paper_grain = 0.22;
                s.decoration = DecorationStyle::None;
                s.mat_bevel = false;
                s.show_palette_dots = false;
                s.bg_mode = BgMode::Preset;
                s.bg_color = [250, 249, 246];
                s.text_color = [22, 22, 22];
                s.muted_color = [117, 114, 108];
                s.accent_bar = false;
                s.font_theme = FontTheme::GallerySerif;
                s.letter_spacing = 0.05;
                s.separator = SeparatorStyle::Dot;
                s.uppercase_specs = false;
                s.logo_tone = LogoTone::Brand;
            },
        },
        BorderPreset {
            id: "photobook-editorial",
            name: "画册跨页",
            tag: "非对称 / 艺术",
            group: PresetGroup::Editorial,
            swatch: [[246, 244, 239], [28, 27, 25], [154, 140, 120]],
            apply: |s| {
                s.frame_style = FrameStyle::EditorialOffset;
                s.composition = Composition::Editorial;
                s.density = BorderDensity::Gallery;
                s.border_scale = 1.0;
                s.footer_scale = 1.05;
                s.optical_bottom_weight = true;
                s.inner_stroke = true;
                s.photo_radius = 0.0;
                s.photo_shadow = 0.14;
                s.paper_grain = 0.26;
                s.decoration = DecorationStyle::OuterKeyline;
                s.mat_bevel = false;
                s.show_palette_dots = true;
                s.bg_mode = BgMode::Preset;
                s.bg_color = [246, 244, 239];
                s.text_color = [28, 27, 25];
                s.muted_color = [118, 113, 104];
                s.accent_bar = false;
                s.font_theme = FontTheme::GallerySerif;
                s.letter_spacing = 0.04;
                s.separator = SeparatorStyle::Dot;
                s.uppercase_specs = false;
                s.logo_tone = LogoTone::Brand;
            },
        },
        BorderPreset {
            id: "oriental-spine",
            name: "东方竖卷",
            tag: "侧栏 / 宣纸",
            group: PresetGroup::Editorial,
            swatch: [[245, 242, 234], [32, 30, 27], [184, 59, 42]],
            apply: |s| {
                s.frame_style = FrameStyle::GallerySide;
                s.composition = Composition::Split;
                s.density = BorderDensity::Gallery;
                s.border_scale = 1.0;
                s.footer_scale = 1.0;
                s.optical_bottom_weight = false;
                s.inner_stroke = true;
                s.photo_radius = 0.0;
                s.photo_shadow = 0.10;
                s.paper_grain = 0.30;
                s.decoration = DecorationStyle::OuterKeyline;
                s.mat_bevel = false;
                s.show_palette_dots = true;
                s.bg_mode = BgMode::Preset;
                s.bg_color = [245, 242, 234];
                s.text_color = [32, 30, 27];
                s.muted_color = [122, 116, 106];
                s.accent_bar = false;
                s.font_theme = FontTheme::GallerySerif;
                s.letter_spacing = 0.06;
                s.separator = SeparatorStyle::Dot;
                s.uppercase_specs = false;
                s.logo_tone = LogoTone::Brand;
            },
        },
        BorderPreset {
            id: "hasselblad-medium",
            name: "哈苏留白",
            tag: "中画幅 / 克制",
            group: PresetGroup::Brand,
            swatch: [[252, 252, 251], [20, 21, 24], [243, 111, 33]],
            apply: |s| {
                s.frame_style = FrameStyle::MuseumMat;
                s.composition = Composition::Centered;
                s.density = BorderDensity::Exhibition;
                s.border_scale = 0.92;
                s.footer_scale = 0.96;
                s.optical_bottom_weight = true;
                s.inner_stroke = true;
                s.photo_radius = 0.0;
                s.photo_shadow = 0.05;
                s.paper_grain = 0.10;
                s.decoration = DecorationStyle::None;
                s.mat_bevel = false;
                s.show_palette_dots = false;
                s.bg_mode = BgMode::Preset;
                s.bg_color = [252, 252, 251];
                s.text_color = [20, 21, 24];
                s.muted_color = [126, 132, 144];
                s.accent_bar = false;
                s.font_theme = FontTheme::ModernSans;
                s.letter_spacing = 0.07;
                s.separator = SeparatorStyle::Space;
                s.uppercase_specs = false;
                s.logo_tone = LogoTone::Brand;
            },
        },
        BorderPreset {
            id: "nocturne-dark",
            name: "暗夜暗房",
            tag: "夜景 / 暗调",
            group: PresetGroup::Gallery,
            swatch: [[16, 17, 20], [234, 236, 239], [235, 204, 0]],
            apply: |s| {
                s.frame_style = FrameStyle::FourSided;
                s.composition = Composition::Split;
                s.density = BorderDensity::Balanced;
                s.border_scale = 0.96;
                s.footer_scale = 1.0;
                s.optical_bottom_weight = true;
                s.inner_stroke = true;
                s.photo_radius = 0.0;
                s.photo_shadow = 0.25;
                s.paper_grain = 0.20;
                s.decoration = DecorationStyle::OuterKeyline;
                s.mat_bevel = false;
                s.show_palette_dots = false;
                s.bg_mode = BgMode::Preset;
                s.bg_color = [16, 17, 20];
                s.text_color = [234, 236, 239];
                s.muted_color = [138, 143, 155];
                s.accent_bar = false;
                s.font_theme = FontTheme::ModernSans;
                s.letter_spacing = 0.05;
                s.separator = SeparatorStyle::Dot;
                s.uppercase_specs = false;
                s.logo_tone = LogoTone::Brand;
            },
        },
        BorderPreset {
            id: "leica-street",
            name: "徕卡人文",
            tag: "底栏 / 扫街",
            group: PresetGroup::Brand,
            swatch: [[255, 255, 255], [17, 18, 20], [237, 28, 36]],
            apply: |s| {
                s.frame_style = FrameStyle::BottomBar;
                s.composition = Composition::Split;
                s.density = BorderDensity::Balanced;
                s.border_scale = 1.0;
                s.footer_scale = 1.04;
                s.optical_bottom_weight = true;
                s.inner_stroke = false;
                s.photo_radius = 0.0;
                s.photo_shadow = 0.0;
                s.paper_grain = 0.04;
                s.decoration = DecorationStyle::None;
                s.mat_bevel = false;
                s.show_palette_dots = false;
                s.bg_mode = BgMode::Preset;
                s.bg_color = [255, 255, 255];
                s.text_color = [17, 18, 20];
                s.muted_color = [118, 123, 132];
                s.accent_color = [237, 28, 36];
                s.accent_bar = true;
                s.font_theme = FontTheme::ModernSans;
                s.letter_spacing = 0.02;
                s.separator = SeparatorStyle::Dot;
                s.uppercase_specs = false;
                s.logo_tone = LogoTone::Brand;
            },
        },
        BorderPreset {
            id: "xmage-atelier",
            name: "XMAGE 秩序",
            tag: "红线 / 商务",
            group: PresetGroup::Brand,
            swatch: [[249, 249, 251], [20, 21, 25], [200, 30, 43]],
            apply: |s| {
                s.frame_style = FrameStyle::FourSided;
                s.composition = Composition::Split;
                s.density = BorderDensity::Balanced;
                s.border_scale = 0.94;
                s.footer_scale = 1.0;
                s.optical_bottom_weight = true;
                s.inner_stroke = true;
                s.photo_radius = 0.0;
                s.photo_shadow = 0.07;
                s.paper_grain = 0.12;
                s.decoration = DecorationStyle::FooterRule;
                s.mat_bevel = false;
                s.show_palette_dots = false;
                s.bg_mode = BgMode::Preset;
                s.bg_color = [249, 249, 251];
                s.text_color = [20, 21, 25];
                s.muted_color = [110, 115, 126];
                s.accent_color = [200, 30, 43];
                s.accent_bar = true;
                s.font_theme = FontTheme::ModernSans;
                s.letter_spacing = 0.04;
                s.separator = SeparatorStyle::Pipe;
                s.uppercase_specs = false;
                s.logo_tone = LogoTone::Brand;
            },
        },
        BorderPreset {
            id: "postage-stamp",
            name: "旅行邮票",
            tag: "齿孔 / 明信片",
            group: PresetGroup::Editorial,
            swatch: [[246, 242, 232], [34, 32, 28], [194, 65, 12]],
            apply: |s| {
                s.frame_style = FrameStyle::PostageStamp;
                s.composition = Composition::Editorial;
                s.density = BorderDensity::Gallery;
                s.border_scale = 1.0;
                s.footer_scale = 1.06;
                s.optical_bottom_weight = true;
                s.inner_stroke = true;
                s.photo_radius = 0.0;
                s.photo_shadow = 0.16;
                s.paper_grain = 0.28;
                s.decoration = DecorationStyle::None;
                s.mat_bevel = false;
                s.show_palette_dots = false;
                s.bg_mode = BgMode::Preset;
                s.bg_color = [246, 242, 232];
                s.text_color = [34, 32, 28];
                s.muted_color = [122, 115, 104];
                s.accent_bar = false;
                s.font_theme = FontTheme::GallerySerif;
                s.letter_spacing = 0.04;
                s.separator = SeparatorStyle::Dot;
                s.uppercase_specs = false;
                s.logo_tone = LogoTone::Brand;
            },
        },
        BorderPreset {
            id: "natgeo-gold",
            name: "国家地理金框",
            tag: "纪实 / 黄框",
            group: PresetGroup::Editorial,
            swatch: [[17, 18, 20], [244, 245, 247], [255, 204, 0]],
            apply: |s| {
                s.frame_style = FrameStyle::NatGeoPortal;
                s.composition = Composition::Split;
                s.density = BorderDensity::Gallery;
                s.border_scale = 1.0;
                s.footer_scale = 1.0;
                s.optical_bottom_weight = true;
                s.inner_stroke = false;
                s.photo_radius = 0.0;
                s.photo_shadow = 0.18;
                s.paper_grain = 0.12;
                s.decoration = DecorationStyle::None;
                s.mat_bevel = false;
                s.show_palette_dots = false;
                s.bg_mode = BgMode::Preset;
                s.bg_color = [17, 18, 20];
                s.text_color = [244, 245, 247];
                s.muted_color = [148, 153, 164];
                s.accent_color = [255, 204, 0];
                s.accent_bar = false;
                s.font_theme = FontTheme::ModernSans;
                s.letter_spacing = 0.05;
                s.separator = SeparatorStyle::Dot;
                s.uppercase_specs = false;
                s.logo_tone = LogoTone::Brand;
            },
        },
        BorderPreset {
            id: "film-rebate",
            name: "暗房胶片",
            tag: "120 片边",
            group: PresetGroup::Film,
            swatch: [[12, 12, 14], [229, 184, 110], [138, 132, 120]],
            apply: |s| {
                s.frame_style = FrameStyle::FilmRebate;
                s.composition = Composition::MinimalLine;
                s.density = BorderDensity::Balanced;
                s.border_scale = 1.0;
                s.footer_scale = 0.94;
                s.optical_bottom_weight = false;
                s.inner_stroke = false;
                s.photo_radius = 3.0;
                s.photo_shadow = 0.0;
                s.paper_grain = 0.36;
                s.decoration = DecorationStyle::None;
                s.mat_bevel = false;
                s.show_palette_dots = false;
                s.bg_mode = BgMode::Preset;
                s.bg_color = [12, 12, 14];
                s.text_color = [229, 184, 110];
                s.muted_color = [178, 145, 92];
                s.accent_bar = false;
                s.font_theme = FontTheme::TechMono;
                s.letter_spacing = 0.09;
                s.separator = SeparatorStyle::Space;
                s.uppercase_specs = true;
                s.logo_tone = LogoTone::Brand;
            },
        },
        BorderPreset {
            id: "viewfinder-evf",
            name: "相机取景器",
            tag: "EVF 视窗",
            group: PresetGroup::Film,
            swatch: [[11, 12, 15], [234, 236, 239], [34, 197, 94]],
            apply: |s| {
                s.frame_style = FrameStyle::ViewfinderHud;
                s.composition = Composition::MinimalLine;
                s.density = BorderDensity::Balanced;
                s.border_scale = 1.0;
                s.footer_scale = 0.96;
                s.optical_bottom_weight = false;
                s.inner_stroke = false;
                s.photo_radius = 0.0;
                s.photo_shadow = 0.0;
                s.paper_grain = 0.10;
                s.decoration = DecorationStyle::None;
                s.mat_bevel = false;
                s.show_palette_dots = false;
                s.bg_mode = BgMode::Preset;
                s.bg_color = [11, 12, 15];
                s.text_color = [234, 236, 239];
                s.muted_color = [154, 161, 174];
                s.accent_bar = false;
                s.font_theme = FontTheme::TechMono;
                s.letter_spacing = 0.07;
                s.separator = SeparatorStyle::Space;
                s.uppercase_specs = true;
                s.logo_tone = LogoTone::Brand;
            },
        },
        BorderPreset {
            id: "cinema-scope",
            name: "宽银幕诗意",
            tag: "电影 / XPAN",
            group: PresetGroup::Film,
            swatch: [[9, 10, 12], [234, 232, 226], [212, 175, 55]],
            apply: |s| {
                s.frame_style = FrameStyle::CinemaLetterbox;
                s.composition = Composition::MinimalLine;
                s.density = BorderDensity::Balanced;
                s.border_scale = 1.0;
                s.footer_scale = 0.94;
                s.optical_bottom_weight = false;
                s.inner_stroke = false;
                s.photo_radius = 0.0;
                s.photo_shadow = 0.0;
                s.paper_grain = 0.12;
                s.decoration = DecorationStyle::FooterRule;
                s.mat_bevel = false;
                s.show_palette_dots = false;
                s.bg_mode = BgMode::Preset;
                s.bg_color = [9, 10, 12];
                s.text_color = [234, 232, 226];
                s.muted_color = [139, 137, 131];
                s.accent_bar = false;
                s.font_theme = FontTheme::TechMono;
                s.letter_spacing = 0.08;
                s.separator = SeparatorStyle::Slash;
                s.uppercase_specs = false;
                s.logo_tone = LogoTone::Brand;
            },
        },
        BorderPreset {
            id: "editorial-print",
            name: "拍立得手帐",
            tag: "相纸 / 日记",
            group: PresetGroup::Film,
            swatch: [[250, 247, 240], [34, 32, 30], [180, 83, 9]],
            apply: |s| {
                s.frame_style = FrameStyle::PolaroidPrint;
                s.composition = Composition::Editorial;
                s.density = BorderDensity::Balanced;
                s.border_scale = 1.0;
                s.footer_scale = 1.24;
                s.optical_bottom_weight = true;
                s.inner_stroke = true;
                s.photo_radius = 0.0;
                s.photo_shadow = 0.10;
                s.paper_grain = 0.24;
                s.decoration = DecorationStyle::None;
                s.mat_bevel = true;
                s.show_palette_dots = false;
                s.bg_mode = BgMode::Preset;
                s.bg_color = [250, 247, 240];
                s.text_color = [34, 32, 30];
                s.muted_color = [122, 116, 108];
                s.accent_bar = false;
                s.font_theme = FontTheme::GallerySerif;
                s.letter_spacing = 0.03;
                s.separator = SeparatorStyle::Dot;
                s.uppercase_specs = false;
                s.logo_tone = LogoTone::Brand;
            },
        },
        BorderPreset {
            id: "fullbleed-overlay",
            name: "画内浮标",
            tag: "原比例 / 玻璃",
            group: PresetGroup::Modern,
            swatch: [[22, 24, 31], [248, 250, 252], [56, 189, 248]],
            apply: |s| {
                s.frame_style = FrameStyle::OverlayGlass;
                s.composition = Composition::Split;
                s.density = BorderDensity::Minimal;
                s.border_scale = 1.0;
                s.footer_scale = 0.92;
                s.optical_bottom_weight = false;
                s.inner_stroke = false;
                s.photo_radius = 0.0;
                s.photo_shadow = 0.0;
                s.paper_grain = 0.0;
                s.decoration = DecorationStyle::None;
                s.mat_bevel = false;
                s.show_palette_dots = false;
                s.bg_mode = BgMode::Preset;
                s.bg_color = [18, 19, 24];
                s.text_color = [248, 250, 252];
                s.muted_color = [195, 202, 212];
                s.accent_bar = false;
                s.font_theme = FontTheme::ModernSans;
                s.letter_spacing = 0.03;
                s.separator = SeparatorStyle::Dot;
                s.uppercase_specs = false;
                s.logo_tone = LogoTone::Brand;
            },
        },
    ]
}

pub fn apply_preset_by_id(settings: &mut FrameSettings, preset_id: &str) {
    let presets = all_border_presets();
    if let Some(p) = presets.iter().find(|p| p.id == preset_id) {
        settings.frame_enabled = true;
        settings.preset_id = p.id.to_string();
        (p.apply)(settings);
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WmGroup {
    All,
    Phone,
    Gallery,
    Artistic,
}

pub struct WatermarkMeta {
    pub style: WatermarkStyle,
    pub group: WmGroup,
    pub label: &'static str,
    pub sub: &'static str,
    pub default_pos: WatermarkPos,
}

/// 15 种手机大厂 / 摄影图库 / 艺术署名水印目录
pub const WATERMARK_CATALOG: &[WatermarkMeta] = &[
    WatermarkMeta { style: WatermarkStyle::ShotOnBrand, group: WmGroup::Phone, label: "Shot on 旗舰标", sub: "官方标 + 机型参数", default_pos: WatermarkPos::BottomLeft },
    WatermarkMeta { style: WatermarkStyle::XmageBadge, group: WmGroup::Phone, label: "XMAGE 硬件标", sub: "克制色标 + 参数", default_pos: WatermarkPos::BottomLeft },
    WatermarkMeta { style: WatermarkStyle::HasselbladBar, group: WmGroup::Phone, label: "哈苏 / 徕卡色条", sub: "竖条 + 双行参数", default_pos: WatermarkPos::BottomLeft },
    WatermarkMeta { style: WatermarkStyle::LiveCapsule, group: WmGroup::Phone, label: "实况磨砂胶囊", sub: "半透明圆角胶囊", default_pos: WatermarkPos::BottomCenter },
    WatermarkMeta { style: WatermarkStyle::Gallery500px, group: WmGroup::Gallery, label: "500px / 图虫", sub: "光圈图标 + 版权", default_pos: WatermarkPos::BottomRight },
    WatermarkMeta { style: WatermarkStyle::StockVcg, group: WmGroup::Gallery, label: "图库防盗网格", sub: "版权框 + 斜线", default_pos: WatermarkPos::Center },
    WatermarkMeta { style: WatermarkStyle::NatGeoBadge, group: WmGroup::Gallery, label: "国家地理黄框", sub: "纪实黄框角标", default_pos: WatermarkPos::BottomLeft },
    WatermarkMeta { style: WatermarkStyle::MagnumCredit, group: WmGroup::Gallery, label: "马格南档案标", sub: "底片编号 + 署名", default_pos: WatermarkPos::BottomRight },
    WatermarkMeta { style: WatermarkStyle::Calligraphy, group: WmGroup::Artistic, label: "手写花体签名", sub: "中英行书 / 花体", default_pos: WatermarkPos::BottomRight },
    WatermarkMeta { style: WatermarkStyle::CinnabarSeal, group: WmGroup::Artistic, label: "中式朱砂闲章", sub: "1-4字古法印章", default_pos: WatermarkPos::BottomRight },
    WatermarkMeta { style: WatermarkStyle::VerticalPoem, group: WmGroup::Artistic, label: "东方竖排题款", sub: "竖排题字 + 小印", default_pos: WatermarkPos::TopRight },
    WatermarkMeta { style: WatermarkStyle::StudioStamp, group: WmGroup::Artistic, label: "圆形摄影印戳", sub: "双环弧字徽章", default_pos: WatermarkPos::BottomRight },
    WatermarkMeta { style: WatermarkStyle::FilmDateStamp, group: WmGroup::Artistic, label: "胶片日期红戳", sub: "石英红字日期", default_pos: WatermarkPos::BottomRight },
    WatermarkMeta { style: WatermarkStyle::MinimalMark, group: WmGroup::Artistic, label: "极简画册角标", sub: "宽字距 + 细线", default_pos: WatermarkPos::BottomRight },
    WatermarkMeta { style: WatermarkStyle::CustomImage, group: WmGroup::Artistic, label: "自定义签名图", sub: "透明 PNG/SVG", default_pos: WatermarkPos::BottomRight },
];
