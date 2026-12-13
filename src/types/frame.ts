export type AspectBucket = 'panoramic' | 'landscape' | 'square' | 'portrait' | 'tall';

export type StudioMode = 'frame' | 'watermark';

export type FrameStyleType =
  | 'bottom-bar'      // 经典底栏（纯净底边）
  | 'four-sided'      // 四边均衡装裱（带底部光学加重）
  | 'museum-mat'      // 画廊大卡纸（带实体内嵌凹槽与纹理）
  | 'gallery-frame'   // 实体画框（外层深色画框 + 内层无酸卡纸）
  | 'glass-card'      // 液态毛玻璃浮卡（高斯底衬 + 磨砂玻璃卡片）
  | 'ambient-blur'    // 高斯光韵（原片柔和散景底衬）
  | 'magazine-cover'  // 画报杂志（顶部刊头线 + 底栏题记）
  | 'editorial-offset'// 画册错落留白（非对称艺术构图）
  | 'gallery-side'    // 东方竖卷（右侧竖向艺术留白）
  | 'film-rebate'     // 暗房胶片片边（120 胶片质感 + 编号微标）
  | 'cinema-letterbox'// 宽银幕上下遮幅
  | 'polaroid-print'  // 拍立得相纸（温润厚底 + 题记）
  | 'postage-stamp'   // 旅行邮票锯齿边（复古齿孔邮票相纸）
  | 'viewfinder-hud'  // 相机取景器（EVF 电子取景器参数框）
  | 'natgeo-portal'   // 国家地理金框（经典纪实黄框）
  | 'overlay-glass';  // 画内浮标（不改变原图比例的悬浮磨砂铭牌）

export type LayoutComposition =
  | 'split'           // 经典左右分栏
  | 'centered'        // 居中展陈两行
  | 'minimal-line'    // 极简单行底栏
  | 'editorial'       // 影展题记（左标题/右器材）
  | 'palette-card';   // 色彩色卡排版（提取原片5色圆点）

export type DecorationStyle =
  | 'none'            // 无装饰线
  | 'outer-keyline'   // 画册极细外框线
  | 'footer-rule'     // 底栏精致分割细线
  | 'viewfinder-marks'// 相机取景器四角微标
  | 'double-mat';     // 双层装裱线

export type FontTheme = 'modern-sans' | 'gallery-serif' | 'tech-mono';

export type SeparatorStyle = 'dot' | 'pipe' | 'slash' | 'space';

export type BackgroundMode =
  | 'preset'          // 跟随题材预设颜色
  | 'auto-luminance'  // 根据画面明暗自动切换深/浅底色
  | 'auto-tint'       // 从画面提取低饱和同色系莫兰迪底色
  | 'custom';         // 用户自选色

export type TargetAspectRatio = 'original' | '4:5' | '3:4' | '1:1' | '16:9';

export type LogoId =
  | 'auto'
  | 'nikon-classic'
  | 'nikon-z'
  | 'nikon-z-mark'
  | 'nikon-minimal'
  | 'nikkor'
  | 'zeiss'
  | 'zeiss-tstar'
  | 'vivo-zeiss'
  | 'vivo'
  | 'leica'
  | 'sony'
  | 'canon'
  | 'fujifilm'
  | 'hasselblad'
  | 'ricoh'
  | 'apple'
  | 'custom'
  | 'none';

export type LogoToneMode = 'brand' | 'monochrome';

export type BorderDensity = 'minimal' | 'balanced' | 'gallery' | 'exhibition';

export type DateFormat = 'dot' | 'dash-time' | 'english';

export type WatermarkCategory = 'phone' | 'gallery' | 'artistic';

export type WatermarkStyle =
  // 手机大厂风格
  | 'shot-on-brand'   // 手机大厂 Shot on 品牌+参数角标
  | 'xmage-badge'     // 华为 XMAGE / 旗舰红标胶囊
  | 'hasselblad-xpan' // 哈苏 / 徕卡双行参数角标
  | 'live-capsule'    // 旗舰实况毛玻璃参数胶囊
  // 摄影图库与版权风格
  | 'gallery-500px'   // 500px / 图虫摄影师版权角标
  | 'stock-vcg'       // 视觉中国 / 图库防盗版权网格标
  | 'natgeo-badge'    // 国家地理经典黄框纪实角标
  | 'magnum-credit'   // 马格南纪实档案编号标
  // 艺术与东方署名风格
  | 'calligraphy'     // 手写花体签名
  | 'cinnabar-seal'   // 中式朱砂闲章
  | 'vertical-poem'   // 东方竖排题款 + 朱砂小印
  | 'studio-stamp'    // 圆形摄影印戳
  | 'film-date-stamp' // 胶片红字日期戳
  | 'minimal-mark'    // 极简画册角标
  | 'custom-image';   // 自定义透明签名图

export type WatermarkPosition =
  | 'top-left'
  | 'top-right'
  | 'bottom-left'
  | 'bottom-center'
  | 'bottom-right'
  | 'center'
  | 'tiled';

export type WatermarkColorMode =
  | 'auto'     // 根据落点画面明暗智能反色
  | 'white'
  | 'black'
  | 'gold'
  | 'cinnabar'
  | 'custom';

export interface WatermarkSettings {
  enabled: boolean;
  style: WatermarkStyle;
  text: string;
  subtext: string;
  position: WatermarkPosition;
  colorMode: WatermarkColorMode;
  customColor: string;
  opacity: number;       // 0.1 - 1.0
  scale: number;         // 0.5 - 2.0
  margin: number;        // 0.02 - 0.14 (relative to photo short edge)
  rotation: number;      // -25 to +25 degrees
  dropShadow: boolean;
  sealStyle: 'filled' | 'outline'; // 朱砂阴文(红底白字) / 阳文(透底红字红框)
  customImageUrl: string | null;
}

export interface ExifData {
  make: string;
  model: string;
  lens: string;
  focalLength: string;
  focalLength35mm: string;
  aperture: string;
  shutterSpeed: string;
  iso: string;
  exposureBias: string;
  dateTaken: string;
  rawDate?: Date | null;
  customTitle: string;
  customSubtitle: string;
}

export interface FieldVisibility {
  logo: boolean;
  camera: boolean;
  lens: boolean;
  focalLength: boolean;
  prefer35mmFocal: boolean;
  aperture: boolean;
  shutterSpeed: boolean;
  iso: boolean;
  exposureBias: boolean;
  dateTaken: boolean;
  customTitle: boolean;
  customSubtitle: boolean;
}

export interface ImageToneProfile {
  avgLuminance: number;
  edgeLuminance: number;
  warmth: number;
  saturation: number;
  dominantColors: string[];
  paletteSwatches: string[];   // 5 curated distinct colors extracted from photo
  harmonizedTintLight: string;
  harmonizedTintDark: string;
  moodTag: string;
  recommendedPresetId: string;
  recommendationReason: string;
}

export interface FrameSettings {
  frameEnabled: boolean;       // 可独立关闭边框，实现「纯艺术水印」模式
  presetId: string;
  frameStyle: FrameStyleType;
  composition: LayoutComposition;
  autoAdaptAspect: boolean;
  targetAspect: TargetAspectRatio;

  // 光学协调比例
  density: BorderDensity;
  borderScale: number;
  footerScale: number;
  opticalBottomWeight: boolean;
  innerStroke: boolean;
  photoRadius: number;
  photoShadow: number;

  // 艺术感与设计感细节
  paperGrain: number;          // 0 - 1 无酸纸 / 暗房微颗粒质感
  decoration: DecorationStyle; // 装饰线条 / 取景器角标 / 双层卡纸线
  matBevel: boolean;           // 画廊内嵌卡纸立体凹槽阴影
  showPaletteDots: boolean;    // 画面色彩提取色卡圆点点缀

  // 题材与色彩适配
  bgMode: BackgroundMode;
  bgColor: string;
  textColor: string;
  mutedTextColor: string;
  accentColor: string;
  blurRadius: number;
  blurBrightness: number;
  accentBar: boolean;

  // 参数排版美学
  fontTheme: FontTheme;
  fontScale: number;
  letterSpacing: number;
  separator: SeparatorStyle;
  dateFormat: DateFormat;
  uppercaseSpecs: boolean;

  // Logo 配置
  logoId: LogoId;
  logoTone: LogoToneMode;
  logoScale: number;
  customLogoDataUrl: string | null;

  // 参数显隐
  fields: FieldVisibility;

  // 艺术水印配置
  watermark: WatermarkSettings;
}

export type PresetCategory = 'brand' | 'gallery' | 'modern' | 'editorial' | 'film';

export interface GenrePreset {
  id: string;
  name: string;
  englishName: string;
  category: PresetCategory;
  genreTags: string[];
  description: string;
  previewSwatch: [string, string, string];
  settings: Partial<FrameSettings>;
}

export interface PhotoItem {
  id: string;
  name: string;
  file?: File;
  objectUrl: string;
  image: HTMLImageElement;
  width: number;
  height: number;
  aspectRatio: number;
  aspectBucket: AspectBucket;
  exif: ExifData;
  detectedLogoId: LogoId;
  toneProfile: ImageToneProfile;
  customSettings?: Partial<FrameSettings> | null;
  isDemo?: boolean;
}

export interface ExportOptions {
  format: 'image/jpeg' | 'image/png' | 'image/webp';
  quality: number;
  maxLongEdge: number;
  filenameSuffix: string;
}
