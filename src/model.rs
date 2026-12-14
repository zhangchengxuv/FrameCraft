use image::RgbaImage;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::sync::Arc;

/// 顶层工作模式：边框 / 水印 / 朋友圈防压缩
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum StudioMode {
    Frame,
    Watermark,
    WeChat,
}

/// 照片画幅分类
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AspectBucket {
    Panoramic, // >= 1.95
    Landscape, // 1.18..1.95
    Square,    // 0.85..1.18
    Portrait,  // 0.62..0.85
    Tall,      // < 0.62
}

/// 16 种边框结构形态
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum FrameStyle {
    FourSided,
    BottomBar,
    GalleryFrame,
    MuseumMat,
    GlassCard,
    AmbientBlur,
    MagazineCover,
    EditorialOffset,
    GallerySide,
    FilmRebate,
    CinemaLetterbox,
    PolaroidPrint,
    PostageStamp,
    ViewfinderHud,
    NatGeoPortal,
    OverlayGlass,
}

/// 5 种底部参数排版构图
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Composition {
    Split,
    Centered,
    PaletteCard,
    MinimalLine,
    Editorial,
}

/// 5 种装裱装饰线
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DecorationStyle {
    None,
    OuterKeyline,
    FooterRule,
    ViewfinderMarks,
    DoubleMat,
}

/// 4 档留白密度
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum BorderDensity {
    Minimal,
    Balanced,
    Gallery,
    Exhibition,
}

/// 输出画幅比例
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TargetAspect {
    Original,
    R3x4,
    R4x5,
    R1x1,
    R16x9,
}

/// 字体风格
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum FontTheme {
    ModernSans,
    GallerySerif,
    TechMono,
}

/// 参数分隔符
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SeparatorStyle {
    Dot,
    Pipe,
    Slash,
    Space,
}

/// 底色模式
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum BgMode {
    Preset,
    AutoLuminance,
    AutoTint,
    Custom,
}

/// 日期显示格式
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DateFormat {
    Dot,
    DashTime,
    English,
}

/// 品牌 Logo 标识
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum LogoId {
    Auto,
    NikonClassic,
    NikonZ,
    NikonZMark,
    NikonMinimal,
    Nikkor,
    Zeiss,
    ZeissTStar,
    VivoZeiss,
    Vivo,
    Leica,
    Sony,
    Canon,
    Fujifilm,
    Hasselblad,
    Ricoh,
    Apple,
    Custom,
    None,
}

/// Logo 色彩模式（默认官方原色标）
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum LogoTone {
    Brand,
    Monochrome,
}

/// 15 种艺术水印款式
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum WatermarkStyle {
    // 手机大厂风
    ShotOnBrand,
    XmageBadge,
    HasselbladBar,
    LiveCapsule,
    // 摄影图库风
    Gallery500px,
    StockVcg,
    NatGeoBadge,
    MagnumCredit,
    // 艺术署名风
    Calligraphy,
    CinnabarSeal,
    VerticalPoem,
    StudioStamp,
    FilmDateStamp,
    MinimalMark,
    CustomImage,
}

/// 水印落点位置
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum WatermarkPos {
    TopLeft,
    TopRight,
    BottomLeft,
    BottomCenter,
    BottomRight,
    Center,
    Tiled,
}

/// 水印色彩模式
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum WatermarkColorMode {
    Auto,
    White,
    Black,
    Gold,
    Cinnabar,
    Custom,
}

/// 微信朋友圈防压缩策略
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum WeChatMode {
    /// 关闭防压缩，按原图或常规分辨率导出
    Off,
    /// 标准防压：常规图短边 1080px + USM 锐化 + 二分体积控压
    Standard1080,
    /// 2:1 长图高像素模式：长边 ≤ 4524px / 短边 ≤ 2262px
    Long2x1,
    /// 横图上下补纯黑边伪装 1:2.05 竖图，突破微信横图 1080 限制
    LandscapeBlackBar2x1,
}

/// 导出图像格式
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ExportFormat {
    Jpeg,
    Png,
}

/// EXIF 元数据（支持自动提取与手动补全）
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ExifData {
    pub make: String,
    pub model: String,
    pub lens: String,
    pub focal_length: String,
    pub focal_length_35mm: String,
    pub aperture: String,
    pub shutter_speed: String,
    pub iso: String,
    pub exposure_bias: String,
    pub date_taken: String,
    pub date_iso: Option<String>, // YYYY-MM-DD HH:MM 便于切换格式
    pub custom_title: String,
    pub custom_subtitle: String,
}

/// EXIF 参数显隐开关
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FieldVisibility {
    pub logo: bool,
    pub camera: bool,
    pub lens: bool,
    pub focal_length: bool,
    pub prefer_35mm: bool,
    pub aperture: bool,
    pub shutter_speed: bool,
    pub iso: bool,
    pub exposure_bias: bool,
    pub date_taken: bool,
    pub custom_title: bool,
    pub custom_subtitle: bool,
}

impl Default for FieldVisibility {
    fn default() -> Self {
        Self {
            logo: true,
            camera: true,
            lens: true,
            focal_length: true,
            prefer_35mm: true,
            aperture: true,
            shutter_speed: true,
            iso: true,
            exposure_bias: false,
            date_taken: true,
            custom_title: false,
            custom_subtitle: false,
        }
    }
}

/// 艺术水印参数
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WatermarkSettings {
    pub enabled: bool,
    pub style: WatermarkStyle,
    pub text: String,
    pub subtext: String,
    pub pos: WatermarkPos,
    pub color_mode: WatermarkColorMode,
    pub custom_color: [u8; 3],
    pub opacity: f32,
    pub scale: f32,
    pub margin: f32,
    pub rotation: f32,
    pub drop_shadow: bool,
    pub seal_filled: bool,
    pub custom_image_path: Option<PathBuf>,
}

impl Default for WatermarkSettings {
    fn default() -> Self {
        Self {
            enabled: false,
            style: WatermarkStyle::ShotOnBrand,
            text: "ChenXZ".to_string(),
            subtext: "PHOTOGRAPHY · 2026".to_string(),
            pos: WatermarkPos::BottomLeft,
            color_mode: WatermarkColorMode::Auto,
            custom_color: [250, 249, 246],
            opacity: 0.85,
            scale: 1.0,
            margin: 0.045,
            rotation: 0.0,
            drop_shadow: true,
            seal_filled: true,
            custom_image_path: None,
        }
    }
}

/// 微信朋友圈防压缩与导出配置
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WeChatConfig {
    pub mode: WeChatMode,
    pub target_kb: u32,      // 目标文件上限（KB），默认 650
    pub sharpen_amount: f32, // 缩图后 USM 屏幕锐化（0.0..1.0），默认 0.35
    pub format: ExportFormat,
    pub jpeg_quality: u8,    // 原图导出品质（70..100）
    pub filename_suffix: String,
}

impl Default for WeChatConfig {
    fn default() -> Self {
        Self {
            mode: WeChatMode::Standard1080,
            target_kb: 650,
            sharpen_amount: 0.35,
            format: ExportFormat::Jpeg,
            jpeg_quality: 94,
            filename_suffix: "_framed".to_string(),
        }
    }
}

/// 完整渲染配置
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FrameSettings {
    pub frame_enabled: bool,
    pub preset_id: String,
    pub frame_style: FrameStyle,
    pub composition: Composition,
    pub auto_adapt_aspect: bool,
    pub target_aspect: TargetAspect,

    pub density: BorderDensity,
    pub border_scale: f32,
    pub footer_scale: f32,
    pub optical_bottom_weight: bool,
    pub inner_stroke: bool,
    pub photo_radius: f32,
    pub photo_shadow: f32,

    pub paper_grain: f32,
    pub decoration: DecorationStyle,
    pub mat_bevel: bool,
    pub show_palette_dots: bool,

    pub bg_mode: BgMode,
    pub bg_color: [u8; 3],
    pub text_color: [u8; 3],
    pub muted_color: [u8; 3],
    pub accent_color: [u8; 3],
    pub blur_radius: f32,
    pub blur_brightness: f32,
    pub accent_bar: bool,

    pub font_theme: FontTheme,
    pub font_scale: f32,
    pub letter_spacing: f32,
    pub separator: SeparatorStyle,
    pub date_format: DateFormat,
    pub uppercase_specs: bool,

    pub logo_id: LogoId,
    pub logo_tone: LogoTone,
    pub logo_scale: f32,
    pub custom_logo_path: Option<PathBuf>,

    pub fields: FieldVisibility,
    pub watermark: WatermarkSettings,
}

impl Default for FrameSettings {
    fn default() -> Self {
        Self {
            frame_enabled: true,
            preset_id: "zeiss-pure".to_string(),
            frame_style: FrameStyle::FourSided,
            composition: Composition::Split,
            auto_adapt_aspect: true,
            target_aspect: TargetAspect::Original,

            density: BorderDensity::Minimal,
            border_scale: 0.96,
            footer_scale: 1.0,
            optical_bottom_weight: true,
            inner_stroke: true,
            photo_radius: 0.0,
            photo_shadow: 0.08,

            paper_grain: 0.16,
            decoration: DecorationStyle::FooterRule,
            mat_bevel: false,
            show_palette_dots: false,

            bg_mode: BgMode::Preset,
            bg_color: [248, 247, 244],
            text_color: [23, 25, 30],
            muted_color: [112, 117, 128],
            accent_color: [20, 30, 140],
            blur_radius: 56.0,
            blur_brightness: 0.68,
            accent_bar: false,

            font_theme: FontTheme::ModernSans,
            font_scale: 1.0,
            letter_spacing: 0.03,
            separator: SeparatorStyle::Dot,
            date_format: DateFormat::Dot,
            uppercase_specs: false,

            logo_id: LogoId::Auto,
            logo_tone: LogoTone::Brand,
            logo_scale: 1.0,
            custom_logo_path: None,

            fields: FieldVisibility::default(),
            watermark: WatermarkSettings::default(),
        }
    }
}

/// 画面影调与主色卡分析结果
#[allow(dead_code)]
#[derive(Debug, Clone)]
pub struct ToneProfile {
    pub avg_luminance: f32,
    pub edge_luminance: f32,
    pub warmth: f32,
    pub saturation: f32,
    pub palette_swatches: Vec<[u8; 3]>,
    pub harmonized_light: [u8; 3],
    pub harmonized_dark: [u8; 3],
    pub mood_tag: String,
    pub recommended_preset: String,
}

/// 载入队列的单张照片项（含全分辨率原图与高速预览代理图）
#[allow(dead_code)]
#[derive(Clone)]
pub struct PhotoItem {
    pub id: u64,
    pub name: String,
    pub path: Option<PathBuf>,
    pub full_image: Arc<RgbaImage>,
    /// 最长边 ≤ 1280px 的轻量代理图，保障拖拽滑块时零卡顿
    pub proxy_image: Arc<RgbaImage>,
    pub width: u32,
    pub height: u32,
    pub aspect_bucket: AspectBucket,
    pub exif: ExifData,
    pub detected_logo: LogoId,
    pub tone: ToneProfile,
    /// 单图独立样式覆盖（None 表示跟随全局）
    pub override_settings: Option<FrameSettings>,
    pub is_demo: bool,
}
