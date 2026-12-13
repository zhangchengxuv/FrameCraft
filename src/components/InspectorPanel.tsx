import React, { useRef, useState } from 'react';
import {
  Camera,
  Check,
  Frame,
  Maximize2,
  Palette,
  RotateCcw,
  Sliders,
  Sparkles,
  Type,
  Upload,
} from 'lucide-react';
import { getLogoPreviewUrl, LOGO_CATALOG } from '../data/logos';
import { GENRE_PRESETS } from '../data/presets';
import type {
  BackgroundMode,
  BorderDensity,
  DateFormat,
  DecorationStyle,
  ExifData,
  FontTheme,
  FrameSettings,
  FrameStyleType,
  LayoutComposition,
  LogoId,
  PhotoItem,
  PresetCategory,
  SeparatorStyle,
  TargetAspectRatio,
} from '../types/frame';

type TabKey = 'genre' | 'proportion' | 'typography' | 'exif';

interface InspectorPanelProps {
  photo: PhotoItem | null;
  settings: FrameSettings;
  isPerPhotoScope: boolean;
  hasCustomOverride: boolean;
  adaptationNote: string | null;
  onToggleScope: (perPhoto: boolean) => void;
  onClearOverride: () => void;
  onUpdateSettings: (patch: Partial<FrameSettings>) => void;
  onUpdateFields: (patch: Partial<FrameSettings['fields']>) => void;
  onApplyPreset: (presetId: string) => void;
  onUpdateExif: (patch: Partial<ExifData>) => void;
}

const FRAME_STYLES: Array<{ id: FrameStyleType; label: string; desc: string }> = [
  { id: 'four-sided', label: '四边均衡', desc: '光学下沉' },
  { id: 'bottom-bar', label: '经典底栏', desc: '纯净底边' },
  { id: 'gallery-frame', label: '画廊实框', desc: '黑框+卡纸' },
  { id: 'museum-mat', label: '画廊卡纸', desc: '影展留白' },
  { id: 'glass-card', label: '液态玻璃', desc: '磨砂浮卡' },
  { id: 'ambient-blur', label: '高斯光韵', desc: '柔光悬浮' },
  { id: 'magazine-cover', label: '画报杂志', desc: '刊头+底栏' },
  { id: 'editorial-offset', label: '画册错落', desc: '非对称留白' },
  { id: 'gallery-side', label: '东方竖栏', desc: '右侧竖排版' },
  { id: 'film-rebate', label: '暗房胶片', desc: '120 片边' },
  { id: 'cinema-letterbox', label: '宽银幕', desc: '上下遮幅' },
  { id: 'polaroid-print', label: '拍立得', desc: '厚底手帐' },
  { id: 'postage-stamp', label: '旅行邮票', desc: '复古齿孔' },
  { id: 'viewfinder-hud', label: '取景器', desc: 'EVF 视窗' },
  { id: 'natgeo-portal', label: '国家地理', desc: '纪实金框' },
  { id: 'overlay-glass', label: '画内浮标', desc: '不加边玻璃' },
];

const PRESET_CATEGORIES: Array<{ id: 'all' | PresetCategory; label: string }> = [
  { id: 'all', label: '全部 22' },
  { id: 'brand', label: '品牌经典' },
  { id: 'gallery', label: '画廊色彩' },
  { id: 'modern', label: '玻璃光韵' },
  { id: 'editorial', label: '画册邮票' },
  { id: 'film', label: '胶片取景' },
];

const COMPOSITIONS: Array<{ id: LayoutComposition; label: string; desc: string }> = [
  { id: 'split', label: '左右分栏', desc: '左器材 · 右参数' },
  { id: 'centered', label: '居中展陈', desc: '画廊对称双行' },
  { id: 'palette-card', label: '色彩色卡', desc: '原片 5 色圆点' },
  { id: 'minimal-line', label: '极简单行', desc: '克制基线' },
  { id: 'editorial', label: '影展题记', desc: '左标题 · 右铭牌' },
];

const DECORATIONS: Array<{ id: DecorationStyle; label: string }> = [
  { id: 'none', label: '无装饰' },
  { id: 'outer-keyline', label: '画册外框线' },
  { id: 'footer-rule', label: '底栏分割线' },
  { id: 'viewfinder-marks', label: '取景器角标' },
  { id: 'double-mat', label: '双层卡纸线' },
];

const DENSITIES: Array<{ id: BorderDensity; label: string }> = [
  { id: 'minimal', label: '极简细边' },
  { id: 'balanced', label: '均衡标准' },
  { id: 'gallery', label: '画廊留白' },
  { id: 'exhibition', label: '影展大框' },
];

const ASPECTS: Array<{ id: TargetAspectRatio; label: string; sub: string }> = [
  { id: 'original', label: '原比例', sub: '不裁不补' },
  { id: '3:4', label: '3:4', sub: '小红书' },
  { id: '4:5', label: '4:5', sub: 'Instagram' },
  { id: '1:1', label: '1:1', sub: '方图' },
  { id: '16:9', label: '16:9', sub: '宽屏' },
];

export const InspectorPanel: React.FC<InspectorPanelProps> = ({
  photo,
  settings,
  isPerPhotoScope,
  hasCustomOverride,
  adaptationNote,
  onToggleScope,
  onClearOverride,
  onUpdateSettings,
  onUpdateFields,
  onApplyPreset,
  onUpdateExif,
}) => {
  const [activeTab, setActiveTab] = useState<TabKey>('genre');
  const [presetCat, setPresetCat] = useState<'all' | PresetCategory>('all');
  const logoFileInputRef = useRef<HTMLInputElement>(null);

  const handleCustomLogoUpload = (e: React.ChangeEvent<HTMLInputElement>) => {
    const file = e.target.files?.[0];
    if (!file) return;
    const reader = new FileReader();
    reader.onload = () => {
      if (typeof reader.result === 'string') {
        onUpdateSettings({
          customLogoDataUrl: reader.result,
          logoId: 'custom',
        });
      }
    };
    reader.readAsDataURL(file);
    e.target.value = '';
  };

  const featuredLogos = LOGO_CATALOG.filter((l) => l.group === 'featured');
  const otherLogos = LOGO_CATALOG.filter((l) => l.group === 'brands' || l.group === 'other');

  return (
    <aside className="w-[330px] xl:w-[376px] shrink-0 h-full border-l border-white/8 bg-[#131519] flex flex-col select-none">
      {/* Scope switch bar: Global vs Current Photo Override */}
      <div className="px-3.5 pt-3 pb-2.5 border-b border-white/8 flex items-center justify-between gap-2">
        <div className="flex items-center p-0.5 rounded-lg bg-white/[0.04] border border-white/6 text-[11px] flex-1">
          <button
            onClick={() => onToggleScope(false)}
            className={`flex-1 py-1.5 rounded-md font-medium transition ${
              !isPerPhotoScope
                ? 'bg-white/12 text-white shadow-sm'
                : 'text-zinc-400 hover:text-zinc-200'
            }`}
          >
            全局统一样式
          </button>
          <button
            onClick={() => onToggleScope(true)}
            className={`flex-1 py-1.5 rounded-md font-medium transition flex items-center justify-center gap-1 ${
              isPerPhotoScope
                ? 'bg-amber-400/20 text-amber-200 border border-amber-400/30'
                : 'text-zinc-400 hover:text-zinc-200'
            }`}
          >
            仅当前照片
            {hasCustomOverride && <span className="w-1.5 h-1.5 rounded-full bg-amber-400" />}
          </button>
        </div>

        {hasCustomOverride && (
          <button
            onClick={onClearOverride}
            title="恢复跟随全局样式"
            className="p-1.5 rounded-lg text-zinc-400 hover:text-amber-300 hover:bg-white/6 transition"
          >
            <RotateCcw className="w-3.5 h-3.5" />
          </button>
        )}
      </div>

      {/* Frame Enable Master Bar */}
      <div className="px-3.5 py-2 border-b border-white/8 bg-[#101216] flex items-center justify-between">
        <div className="flex items-center gap-1.5">
          <Frame className="w-3.5 h-3.5 text-amber-400" />
          <span className="text-xs font-semibold text-white">启用艺术边框</span>
        </div>
        <button
          onClick={() => onUpdateSettings({ frameEnabled: !settings.frameEnabled })}
          className={`w-10 h-5.5 rounded-full p-0.5 transition ${
            settings.frameEnabled ? 'bg-amber-400' : 'bg-white/15'
          }`}
        >
          <div
            className={`w-4.5 h-4.5 rounded-full bg-zinc-950 transition-transform ${
              settings.frameEnabled ? 'translate-x-4.5' : 'translate-x-0'
            }`}
          />
        </button>
      </div>

      {/* 4 Focused Tabs for Border Studio */}
      <div className="grid grid-cols-4 border-b border-white/8 bg-[#101216] px-2 pt-1 gap-1">
        {(
          [
            ['genre', '边框风格', Palette],
            ['proportion', '比例质感', Maximize2],
            ['typography', '排版Logo', Type],
            ['exif', '参数EXIF', Camera],
          ] as const
        ).map(([key, label, Icon]) => {
          const active = activeTab === key;
          return (
            <button
              key={key}
              onClick={() => setActiveTab(key)}
              className={`flex flex-col items-center gap-1 py-2 rounded-t-lg text-[10.5px] font-medium border-b-2 transition ${
                active
                  ? 'border-amber-400 text-amber-300 bg-white/[0.03]'
                  : 'border-transparent text-zinc-400 hover:text-zinc-200'
              }`}
            >
              <Icon className="w-3.5 h-3.5" />
              <span>{label}</span>
            </button>
          );
        })}
      </div>

      {/* Scrollable Tab Content */}
      <div className="flex-1 overflow-y-auto px-4 py-4 space-y-5 text-xs">
        {/* ================= TAB 1: ARTISTIC GENRE & FRAME ================= */}
        {activeTab === 'genre' && (
          <>
            {/* Smart recommendation + extracted 5-color photo palette */}
            {photo && (
              <div className="p-3 rounded-xl bg-gradient-to-br from-amber-500/10 via-amber-500/5 to-transparent border border-amber-400/20 space-y-2">
                <div className="flex items-center justify-between gap-2">
                  <div className="flex items-center gap-1.5 text-amber-300 font-medium text-[11px]">
                    <Sparkles className="w-3.5 h-3.5 shrink-0" />
                    <span className="truncate">影调：{photo.toneProfile.moodTag}</span>
                  </div>
                  {settings.presetId !== photo.toneProfile.recommendedPresetId && (
                    <button
                      onClick={() => onApplyPreset(photo.toneProfile.recommendedPresetId)}
                      className="px-2 py-0.5 rounded-md bg-amber-400 text-zinc-950 font-semibold text-[10px] hover:bg-amber-300 transition shrink-0"
                    >
                      一键适配
                    </button>
                  )}
                </div>
                <p className="text-[11px] text-zinc-400 leading-relaxed">
                  {photo.toneProfile.recommendationReason}
                </p>
                {/* Extracted 5-color story */}
                <div className="flex items-center justify-between pt-0.5">
                  <span className="text-[10px] text-zinc-500">原片提取色卡</span>
                  <div className="flex items-center gap-1.5">
                    {photo.toneProfile.paletteSwatches.map((hex, idx) => (
                      <button
                        key={idx}
                        title={`设为自定义底色 (${hex})`}
                        onClick={() => onUpdateSettings({ bgMode: 'custom', bgColor: hex })}
                        className="w-4 h-4 rounded-full border border-white/25 hover:scale-125 transition"
                        style={{ backgroundColor: hex }}
                      />
                    ))}
                  </div>
                </div>
              </div>
            )}

            {/* 18 Artistic Genre Presets with Category Filter */}
            <section>
              <div className="flex items-center justify-between mb-2">
                <span className="text-[11px] font-semibold uppercase tracking-wider text-zinc-400">
                  22 套精选边框模板
                </span>
                <span className="text-[10px] text-zinc-500">默认官方原色标</span>
              </div>

              <div className="flex flex-wrap gap-1 mb-2.5">
                {PRESET_CATEGORIES.map((cat) => (
                  <button
                    key={cat.id}
                    onClick={() => setPresetCat(cat.id)}
                    className={`px-2 py-1 rounded-md text-[10px] font-medium transition ${
                      presetCat === cat.id
                        ? 'bg-amber-400/20 text-amber-200 border border-amber-400/40'
                        : 'bg-white/[0.03] text-zinc-400 border border-white/6 hover:text-zinc-200'
                    }`}
                  >
                    {cat.label}
                  </button>
                ))}
              </div>

              <div className="grid grid-cols-2 gap-2">
                {GENRE_PRESETS.filter(
                  (p) => presetCat === 'all' || p.category === presetCat
                ).map((preset) => {
                  const active = settings.presetId === preset.id;
                  const isRecommended = photo?.toneProfile.recommendedPresetId === preset.id;
                  return (
                    <button
                      key={preset.id}
                      onClick={() => onApplyPreset(preset.id)}
                      title={preset.description}
                      className={`group relative p-2.5 rounded-xl border text-left transition ${
                        active
                          ? 'border-amber-400/80 bg-amber-400/10'
                          : 'border-white/8 bg-white/[0.02] hover:border-white/20 hover:bg-white/[0.04]'
                      }`}
                    >
                      <div className="flex items-center justify-between mb-1.5">
                        <div className="flex items-center gap-1">
                          {preset.previewSwatch.map((hex, idx) => (
                            <span
                              key={idx}
                              className="w-2.5 h-2.5 rounded-full border border-white/20"
                              style={{ backgroundColor: hex }}
                            />
                          ))}
                        </div>
                        {isRecommended && (
                          <span className="text-[9px] px-1.5 py-0.5 rounded bg-amber-400/20 text-amber-300 font-medium">
                            推荐
                          </span>
                        )}
                      </div>
                      <div className="font-semibold text-zinc-100 text-[11px]">{preset.name}</div>
                      <div className="flex flex-wrap gap-1 mt-1">
                        {preset.genreTags.slice(0, 2).map((tag) => (
                          <span
                            key={tag}
                            className="text-[9px] px-1.5 py-0.5 rounded bg-white/[0.05] text-zinc-400"
                          >
                            {tag}
                          </span>
                        ))}
                      </div>
                    </button>
                  );
                })}
              </div>
            </section>

            {/* 16 Frame Geometries */}
            <section>
              <div className="text-[11px] font-semibold uppercase tracking-wider text-zinc-400 mb-2">
                边框结构形态 (16 种)
              </div>
              <div className="grid grid-cols-3 gap-1.5">
                {FRAME_STYLES.map((item) => {
                  const active = settings.frameStyle === item.id;
                  return (
                    <button
                      key={item.id}
                      onClick={() => onUpdateSettings({ frameStyle: item.id })}
                      className={`p-2 rounded-lg border text-left transition ${
                        active
                          ? 'border-amber-400/70 bg-amber-400/10 text-white'
                          : 'border-white/8 bg-white/[0.02] text-zinc-400 hover:border-white/20'
                      }`}
                    >
                      <div className="font-medium text-[11px]">{item.label}</div>
                      <div className="text-[9px] opacity-65 mt-0.5">{item.desc}</div>
                    </button>
                  );
                })}
              </div>
            </section>

            {/* Background Color Strategy */}
            {settings.frameStyle !== 'ambient-blur' && settings.frameStyle !== 'glass-card' ? (
              <section className="space-y-2.5">
                <div className="text-[11px] font-semibold uppercase tracking-wider text-zinc-400">
                  底色与画面和谐策略
                </div>
                <div className="grid grid-cols-2 gap-1.5">
                  {(
                    [
                      ['preset', '预设艺术纸色'],
                      ['auto-luminance', '随画面自动黑/白'],
                      ['auto-tint', '自动提取同色莫兰迪'],
                      ['custom', '自定义色板'],
                    ] as Array<[BackgroundMode, string]>
                  ).map(([mode, label]) => (
                    <button
                      key={mode}
                      onClick={() => onUpdateSettings({ bgMode: mode })}
                      className={`py-2 px-2.5 rounded-lg border text-[11px] font-medium transition text-left ${
                        settings.bgMode === mode
                          ? 'border-amber-400/70 bg-amber-400/10 text-amber-200'
                          : 'border-white/8 bg-white/[0.02] text-zinc-400 hover:border-white/20'
                      }`}
                    >
                      {label}
                    </button>
                  ))}
                </div>

                {/* Curated paper swatches */}
                <div className="flex items-center justify-between gap-2 pt-1">
                  <div className="flex items-center gap-1.5 flex-wrap">
                    {[
                      { color: '#FAFAFA', name: '美术雪白' },
                      { color: '#F3EFE6', name: '无酸棉纸' },
                      { color: '#EAE6DD', name: '宣纸暖米' },
                      { color: '#E6EAEE', name: '北欧冷灰' },
                      { color: '#1B1D22', name: '暗房石墨' },
                      { color: '#0C0D10', name: '丝绒曜黑' },
                    ].map((sw) => (
                      <button
                        key={sw.color}
                        title={sw.name}
                        onClick={() =>
                          onUpdateSettings({ bgMode: 'custom', bgColor: sw.color })
                        }
                        className={`w-5.5 h-5.5 rounded-full border transition hover:scale-110 ${
                          settings.bgMode === 'custom' && settings.bgColor === sw.color
                            ? 'border-amber-400 ring-2 ring-amber-400/30'
                            : 'border-white/20'
                        }`}
                        style={{ backgroundColor: sw.color }}
                      />
                    ))}
                    {photo && (
                      <>
                        <span className="w-px h-4 bg-white/10 mx-0.5" />
                        <button
                          title="原片莫兰迪浅底"
                          onClick={() =>
                            onUpdateSettings({
                              bgMode: 'custom',
                              bgColor: photo.toneProfile.harmonizedTintLight,
                            })
                          }
                          className="w-5.5 h-5.5 rounded-full border border-white/30 hover:scale-110 transition"
                          style={{ backgroundColor: photo.toneProfile.harmonizedTintLight }}
                        />
                        <button
                          title="原片莫兰迪深底"
                          onClick={() =>
                            onUpdateSettings({
                              bgMode: 'custom',
                              bgColor: photo.toneProfile.harmonizedTintDark,
                            })
                          }
                          className="w-5.5 h-5.5 rounded-full border border-white/30 hover:scale-110 transition"
                          style={{ backgroundColor: photo.toneProfile.harmonizedTintDark }}
                        />
                      </>
                    )}
                  </div>

                  <label className="flex items-center gap-1 text-[10px] text-zinc-400 cursor-pointer shrink-0">
                    <input
                      type="color"
                      value={settings.bgColor}
                      onChange={(e) =>
                        onUpdateSettings({ bgMode: 'custom', bgColor: e.target.value })
                      }
                      className="w-5 h-5 rounded border-0 bg-transparent cursor-pointer"
                    />
                    取色
                  </label>
                </div>
              </section>
            ) : (
              <section className="space-y-3 p-3 rounded-xl bg-white/[0.03] border border-white/8">
                <div className="text-[11px] font-semibold text-zinc-300">高斯光韵底衬参数</div>
                <div>
                  <div className="flex justify-between text-[11px] text-zinc-400 mb-1">
                    <span>高斯模糊强度</span>
                    <span className="font-mono text-zinc-200">{settings.blurRadius}%</span>
                  </div>
                  <input
                    type="range"
                    min={20}
                    max={100}
                    step={2}
                    value={settings.blurRadius}
                    onChange={(e) => onUpdateSettings({ blurRadius: parseInt(e.target.value, 10) })}
                    className="w-full studio-slider"
                  />
                </div>
                <div>
                  <div className="flex justify-between text-[11px] text-zinc-400 mb-1">
                    <span>氛围底衬明度</span>
                    <span className="font-mono text-zinc-200">
                      {Math.round(settings.blurBrightness * 100)}%
                    </span>
                  </div>
                  <input
                    type="range"
                    min={0.35}
                    max={1.1}
                    step={0.05}
                    value={settings.blurBrightness}
                    onChange={(e) =>
                      onUpdateSettings({ blurBrightness: parseFloat(e.target.value) })
                    }
                    className="w-full studio-slider"
                  />
                </div>
              </section>
            )}
          </>
        )}

        {/* ================= TAB 2: PROPORTION, TEXTURE & CRAFT ================= */}
        {activeTab === 'proportion' && (
          <>
            {/* Aspect-Ratio Auto-Adaptation Switch */}
            <section className="p-3 rounded-xl bg-white/[0.03] border border-white/8 space-y-2">
              <div className="flex items-center justify-between">
                <div>
                  <div className="font-semibold text-zinc-100 text-xs">
                    多比例智能自适应引擎
                  </div>
                  <div className="text-[10px] text-zinc-400 mt-0.5">
                    横图 / 竖图 / 宽银幕 / 9:16 各自匹配最佳比例与排版
                  </div>
                </div>
                <button
                  onClick={() =>
                    onUpdateSettings({ autoAdaptAspect: !settings.autoAdaptAspect })
                  }
                  className={`w-10 h-5.5 rounded-full p-0.5 transition shrink-0 ${
                    settings.autoAdaptAspect ? 'bg-amber-400' : 'bg-white/15'
                  }`}
                >
                  <div
                    className={`w-4.5 h-4.5 rounded-full bg-zinc-950 transition-transform ${
                      settings.autoAdaptAspect ? 'translate-x-4.5' : 'translate-x-0'
                    }`}
                  />
                </button>
              </div>
              {adaptationNote && (
                <div className="text-[10px] text-amber-300/90 bg-amber-400/10 border border-amber-400/20 rounded-lg px-2.5 py-1.5">
                  ✓ {adaptationNote}
                </div>
              )}
            </section>

            {/* Target Output Aspect Ratio */}
            <section>
              <div className="text-[11px] font-semibold uppercase tracking-wider text-zinc-400 mb-2">
                输出画幅比例（社交平台直出）
              </div>
              <div className="grid grid-cols-5 gap-1.5">
                {ASPECTS.map((ar) => {
                  const active = settings.targetAspect === ar.id;
                  return (
                    <button
                      key={ar.id}
                      onClick={() => onUpdateSettings({ targetAspect: ar.id })}
                      className={`py-2 px-1 rounded-lg border text-center transition ${
                        active
                          ? 'border-amber-400/80 bg-amber-400/12 text-white'
                          : 'border-white/8 bg-white/[0.02] text-zinc-400 hover:border-white/20'
                      }`}
                    >
                      <div className="font-semibold text-[11px]">{ar.label}</div>
                      <div className="text-[9px] opacity-65 mt-0.5 truncate">{ar.sub}</div>
                    </button>
                  );
                })}
              </div>
            </section>

            {/* Optical Margin Density */}
            <section>
              <div className="flex items-center justify-between mb-2">
                <span className="text-[11px] font-semibold uppercase tracking-wider text-zinc-400">
                  留白呼吸感档位
                </span>
                <span className="text-[10px] text-zinc-500">几何均值光学缩放</span>
              </div>
              <div className="grid grid-cols-4 gap-1.5">
                {DENSITIES.map((d) => {
                  const active = settings.density === d.id;
                  return (
                    <button
                      key={d.id}
                      onClick={() => onUpdateSettings({ density: d.id })}
                      className={`py-2 px-1.5 rounded-lg border text-[11px] font-medium transition ${
                        active
                          ? 'border-amber-400/80 bg-amber-400/12 text-amber-200'
                          : 'border-white/8 bg-white/[0.02] text-zinc-400 hover:border-white/20'
                      }`}
                    >
                      {d.label}
                    </button>
                  );
                })}
              </div>
            </section>

            {/* Artistic Decoration Line Selector */}
            <section>
              <div className="text-[11px] font-semibold uppercase tracking-wider text-zinc-400 mb-2">
                艺术装饰线条与角标
              </div>
              <div className="flex flex-wrap gap-1.5">
                {DECORATIONS.map((dec) => {
                  const active = settings.decoration === dec.id;
                  return (
                    <button
                      key={dec.id}
                      onClick={() => onUpdateSettings({ decoration: dec.id })}
                      className={`px-2.5 py-1.5 rounded-lg border text-[11px] font-medium transition ${
                        active
                          ? 'border-amber-400/80 bg-amber-400/12 text-amber-200'
                          : 'border-white/8 bg-white/[0.02] text-zinc-400 hover:border-white/20'
                      }`}
                    >
                      {dec.label}
                    </button>
                  );
                })}
              </div>
            </section>

            {/* Fine Proportion & Texture Sliders */}
            <section className="space-y-3.5">
              <div>
                <div className="flex justify-between text-[11px] text-zinc-400 mb-1">
                  <span>美术纸 / 胶片颗粒肌理</span>
                  <span className="font-mono text-zinc-200">
                    {Math.round(settings.paperGrain * 100)}%
                  </span>
                </div>
                <input
                  type="range"
                  min={0}
                  max={0.7}
                  step={0.04}
                  value={settings.paperGrain}
                  onChange={(e) =>
                    onUpdateSettings({ paperGrain: parseFloat(e.target.value) })
                  }
                  className="w-full studio-slider"
                />
              </div>

              <div>
                <div className="flex justify-between text-[11px] text-zinc-400 mb-1">
                  <span>边框宽度微调</span>
                  <span className="font-mono text-zinc-200">
                    {Math.round(settings.borderScale * 100)}%
                  </span>
                </div>
                <input
                  type="range"
                  min={0.5}
                  max={1.8}
                  step={0.05}
                  value={settings.borderScale}
                  onChange={(e) =>
                    onUpdateSettings({ borderScale: parseFloat(e.target.value) })
                  }
                  className="w-full studio-slider"
                />
              </div>

              <div>
                <div className="flex justify-between text-[11px] text-zinc-400 mb-1">
                  <span>铭牌栏高度 / 宽度</span>
                  <span className="font-mono text-zinc-200">
                    {Math.round(settings.footerScale * 100)}%
                  </span>
                </div>
                <input
                  type="range"
                  min={0.7}
                  max={1.5}
                  step={0.05}
                  value={settings.footerScale}
                  onChange={(e) =>
                    onUpdateSettings({ footerScale: parseFloat(e.target.value) })
                  }
                  className="w-full studio-slider"
                />
              </div>

              <div>
                <div className="flex justify-between text-[11px] text-zinc-400 mb-1">
                  <span>画面双层立体柔影</span>
                  <span className="font-mono text-zinc-200">
                    {Math.round(settings.photoShadow * 100)}%
                  </span>
                </div>
                <input
                  type="range"
                  min={0}
                  max={1}
                  step={0.05}
                  value={settings.photoShadow}
                  onChange={(e) =>
                    onUpdateSettings({ photoShadow: parseFloat(e.target.value) })
                  }
                  className="w-full studio-slider"
                />
              </div>

              <div>
                <div className="flex justify-between text-[11px] text-zinc-400 mb-1">
                  <span>照片微圆角</span>
                  <span className="font-mono text-zinc-200">{settings.photoRadius}</span>
                </div>
                <input
                  type="range"
                  min={0}
                  max={28}
                  step={1}
                  value={settings.photoRadius}
                  onChange={(e) =>
                    onUpdateSettings({ photoRadius: parseInt(e.target.value, 10) })
                  }
                  className="w-full studio-slider"
                />
              </div>
            </section>

            {/* Detail Craft Toggles */}
            <section className="space-y-2">
              {(
                [
                  [
                    'matBevel',
                    '画廊卡纸 45° 内嵌凹槽',
                    '模拟实体博物馆装裱开窗的细腻光影层次',
                  ],
                  [
                    'showPaletteDots',
                    '显示原片 5 色色彩色卡圆点',
                    '提取画面主色点缀于边框，增强艺术整体感',
                  ],
                  [
                    'opticalBottomWeight',
                    '底部光学加重 (画廊装裱法则)',
                    '微增底边留白，消除视觉下坠感',
                  ],
                  [
                    'innerStroke',
                    '画面极细内框线',
                    '浅色照片配白边时清晰界定边缘',
                  ],
                ] as const
              ).map(([key, title, desc]) => (
                <label
                  key={key}
                  className="flex items-center justify-between p-2.5 rounded-xl bg-white/[0.02] border border-white/6 cursor-pointer hover:border-white/15 transition"
                >
                  <div>
                    <div className="text-zinc-200 font-medium text-[11px]">{title}</div>
                    <div className="text-[10px] text-zinc-500">{desc}</div>
                  </div>
                  <input
                    type="checkbox"
                    checked={settings[key]}
                    onChange={(e) => onUpdateSettings({ [key]: e.target.checked })}
                    className="accent-amber-400 w-4 h-4 rounded shrink-0 ml-2"
                  />
                </label>
              ))}
            </section>
          </>
        )}

        {/* ================= TAB 3: TYPOGRAPHY & OFFICIAL LOGOS ================= */}
        {activeTab === 'typography' && (
          <>
            {/* Authentic Official Vector Logos with Live Thumbnail Previews */}
            <section className="space-y-2.5">
              <div className="flex items-center justify-between">
                <span className="text-[11px] font-semibold uppercase tracking-wider text-zinc-400">
                  官方矢量 Logo · 尼康 & vivo 蔡司
                </span>
                <button
                  onClick={() => logoFileInputRef.current?.click()}
                  className="flex items-center gap-1 text-[10px] text-amber-300 hover:text-amber-200"
                >
                  <Upload className="w-3 h-3" />
                  上传自定义
                </button>
                <input
                  ref={logoFileInputRef}
                  type="file"
                  accept="image/png,image/svg+xml,image/webp"
                  onChange={handleCustomLogoUpload}
                  className="hidden"
                />
              </div>

              {/* Auto-detect pill */}
              <button
                onClick={() =>
                  onUpdateSettings({
                    logoId: 'auto',
                    fields: { ...settings.fields, logo: true },
                  })
                }
                className={`w-full flex items-center justify-between px-3 py-2 rounded-lg border text-left transition ${
                  settings.logoId === 'auto'
                    ? 'border-amber-400/80 bg-amber-400/12 text-amber-100'
                    : 'border-white/8 bg-white/[0.02] text-zinc-300 hover:border-white/20'
                }`}
              >
                <span className="text-[11px] font-medium">自动识别品牌官方 Logo（按 EXIF）</span>
                <span className="text-[9px] px-1.5 py-0.5 rounded bg-amber-400/20 text-amber-300 font-semibold">
                  AUTO
                </span>
              </button>

              {/* Featured Nikon & vivo/ZEISS cards with REAL SVG preview */}
              <div className="grid grid-cols-3 gap-1.5">
                {featuredLogos.map((logo) => {
                  const active = settings.logoId === logo.id;
                  return (
                    <button
                      key={logo.id}
                      onClick={() =>
                        onUpdateSettings({
                          logoId: logo.id as LogoId,
                          fields: { ...settings.fields, logo: true },
                        })
                      }
                      className={`flex flex-col items-center justify-between p-2 rounded-xl border transition ${
                        active
                          ? 'border-amber-400/85 bg-amber-400/12 text-white'
                          : 'border-white/8 bg-white/[0.025] text-zinc-300 hover:border-white/20'
                      }`}
                    >
                      <div className="h-7 w-full rounded-md bg-[#f4f4f6] flex items-center justify-center px-1.5 py-1 mb-1.5 overflow-hidden">
                        {getLogoPreviewUrl(logo) && (
                          <img
                            src={getLogoPreviewUrl(logo)!}
                            alt={logo.label}
                            className="max-h-full max-w-full object-contain"
                          />
                        )}
                      </div>
                      <span className="text-[10px] font-medium truncate w-full text-center">
                        {logo.label}
                      </span>
                    </button>
                  );
                })}
              </div>

              {/* Other Official Camera Brands with SVG preview */}
              <div className="pt-1">
                <div className="text-[10px] text-zinc-500 mb-1.5">其他品牌官方矢量标</div>
                <div className="grid grid-cols-3 gap-1.5">
                  {otherLogos.map((logo) => {
                    const active = settings.logoId === logo.id;
                    return (
                      <button
                        key={logo.id}
                        onClick={() => {
                          if (logo.id === 'custom' && !settings.customLogoDataUrl) {
                            logoFileInputRef.current?.click();
                            return;
                          }
                          onUpdateSettings({
                            logoId: logo.id as LogoId,
                            fields: { ...settings.fields, logo: logo.id !== 'none' },
                          });
                        }}
                        className={`flex flex-col items-center justify-center p-1.5 rounded-lg border text-[10px] transition ${
                          active
                            ? 'border-amber-400/80 bg-amber-400/12 text-amber-200'
                            : 'border-white/8 bg-white/[0.02] text-zinc-400 hover:text-zinc-200 hover:border-white/20'
                        }`}
                      >
                        {getLogoPreviewUrl(logo) ? (
                          <div className="h-5 w-full rounded bg-[#f4f4f6] flex items-center justify-center px-1.5 py-0.5 mb-1 overflow-hidden">
                            <img
                              src={getLogoPreviewUrl(logo)!}
                              alt={logo.label}
                              className="max-h-full max-w-full object-contain"
                            />
                          </div>
                        ) : null}
                        <span className="truncate w-full text-center">{logo.label}</span>
                      </button>
                    );
                  })}
                </div>
              </div>

              {/* Logo Tone & Scale */}
              <div className="grid grid-cols-2 gap-2 pt-1">
                <button
                  onClick={() => onUpdateSettings({ logoTone: 'brand' })}
                  className={`py-1.5 rounded-lg border text-[11px] transition ${
                    settings.logoTone === 'brand'
                      ? 'border-amber-400/70 bg-amber-400/10 text-amber-200'
                      : 'border-white/8 bg-white/[0.02] text-zinc-400'
                  }`}
                >
                  官方原色标
                </button>
                <button
                  onClick={() => onUpdateSettings({ logoTone: 'monochrome' })}
                  className={`py-1.5 rounded-lg border text-[11px] transition ${
                    settings.logoTone === 'monochrome'
                      ? 'border-amber-400/70 bg-amber-400/10 text-amber-200'
                      : 'border-white/8 bg-white/[0.02] text-zinc-400'
                  }`}
                >
                  画廊单色标
                </button>
              </div>

              <div>
                <div className="flex justify-between text-[11px] text-zinc-400 mb-1">
                  <span>Logo 视觉大小</span>
                  <span className="font-mono text-zinc-200">
                    {Math.round(settings.logoScale * 100)}%
                  </span>
                </div>
                <input
                  type="range"
                  min={0.65}
                  max={1.45}
                  step={0.05}
                  value={settings.logoScale}
                  onChange={(e) => onUpdateSettings({ logoScale: parseFloat(e.target.value) })}
                  className="w-full studio-slider"
                />
              </div>
            </section>

            {/* 5 Composition Layouts */}
            <section>
              <div className="text-[11px] font-semibold uppercase tracking-wider text-zinc-400 mb-2">
                参数排版构图
              </div>
              <div className="grid grid-cols-2 gap-1.5">
                {COMPOSITIONS.map((c) => {
                  const active = settings.composition === c.id;
                  return (
                    <button
                      key={c.id}
                      onClick={() => onUpdateSettings({ composition: c.id })}
                      className={`p-2 rounded-lg border text-left transition ${
                        active
                          ? 'border-amber-400/70 bg-amber-400/10 text-white'
                          : 'border-white/8 bg-white/[0.02] text-zinc-400 hover:border-white/20'
                      }`}
                    >
                      <div className="font-medium text-[11px]">{c.label}</div>
                      <div className="text-[9px] opacity-65 mt-0.5">{c.desc}</div>
                    </button>
                  );
                })}
              </div>
            </section>

            {/* Font Aesthetics */}
            <section>
              <div className="text-[11px] font-semibold uppercase tracking-wider text-zinc-400 mb-2">
                字体美学搭配
              </div>
              <div className="grid grid-cols-3 gap-1.5">
                {(
                  [
                    ['modern-sans', '现代无衬线', 'Inter / 干净'],
                    ['gallery-serif', '画廊衬线', 'Playfair / 典雅'],
                    ['tech-mono', '精密等宽', 'Mono / 机械感'],
                  ] as Array<[FontTheme, string, string]>
                ).map(([id, title, sub]) => (
                  <button
                    key={id}
                    onClick={() => onUpdateSettings({ fontTheme: id })}
                    className={`p-2 rounded-lg border text-left transition ${
                      settings.fontTheme === id
                        ? 'border-amber-400/70 bg-amber-400/10 text-white'
                        : 'border-white/8 bg-white/[0.02] text-zinc-400 hover:border-white/20'
                    }`}
                  >
                    <div className="font-medium text-[11px]">{title}</div>
                    <div className="text-[9px] opacity-65 mt-0.5">{sub}</div>
                  </button>
                ))}
              </div>
            </section>

            {/* Separator & Date format */}
            <section className="grid grid-cols-2 gap-3">
              <div>
                <div className="text-[11px] text-zinc-400 mb-1.5">参数分隔符</div>
                <div className="grid grid-cols-4 gap-1">
                  {(
                    [
                      ['dot', '·'],
                      ['pipe', '|'],
                      ['slash', '/'],
                      ['space', '空'],
                    ] as Array<[SeparatorStyle, string]>
                  ).map(([sep, label]) => (
                    <button
                      key={sep}
                      onClick={() => onUpdateSettings({ separator: sep })}
                      className={`py-1.5 rounded-md border text-[11px] font-mono transition ${
                        settings.separator === sep
                          ? 'border-amber-400/70 bg-amber-400/10 text-amber-200'
                          : 'border-white/8 bg-white/[0.02] text-zinc-400'
                      }`}
                    >
                      {label}
                    </button>
                  ))}
                </div>
              </div>

              <div>
                <div className="text-[11px] text-zinc-400 mb-1.5">日期格式</div>
                <select
                  value={settings.dateFormat}
                  onChange={(e) =>
                    onUpdateSettings({ dateFormat: e.target.value as DateFormat })
                  }
                  className="w-full py-1.5 px-2 rounded-md bg-[#0f1014] border border-white/10 text-zinc-200 text-[11px] outline-none"
                >
                  <option value="dot">2026.12.13</option>
                  <option value="dash-time">2026-12-13 18:30</option>
                  <option value="english">DEC 13, 2026</option>
                </select>
              </div>
            </section>

            {/* Typography Fine Sliders */}
            <section className="space-y-3">
              <div>
                <div className="flex justify-between text-[11px] text-zinc-400 mb-1">
                  <span>整体字号倍率</span>
                  <span className="font-mono text-zinc-200">
                    {Math.round(settings.fontScale * 100)}%
                  </span>
                </div>
                <input
                  type="range"
                  min={0.75}
                  max={1.3}
                  step={0.05}
                  value={settings.fontScale}
                  onChange={(e) => onUpdateSettings({ fontScale: parseFloat(e.target.value) })}
                  className="w-full studio-slider"
                />
              </div>

              <div>
                <div className="flex justify-between text-[11px] text-zinc-400 mb-1">
                  <span>字间距 (呼吸感 Tracking)</span>
                  <span className="font-mono text-zinc-200">
                    {(settings.letterSpacing * 100).toFixed(0)}
                  </span>
                </div>
                <input
                  type="range"
                  min={0}
                  max={0.14}
                  step={0.01}
                  value={settings.letterSpacing}
                  onChange={(e) =>
                    onUpdateSettings({ letterSpacing: parseFloat(e.target.value) })
                  }
                  className="w-full studio-slider"
                />
              </div>

              <label className="flex items-center justify-between p-2.5 rounded-xl bg-white/[0.02] border border-white/6 cursor-pointer">
                <div>
                  <div className="text-zinc-200 font-medium text-[11px]">品牌微细色条点缀</div>
                  <div className="text-[10px] text-zinc-500">
                    在左右分栏左侧增加品牌点缀竖条（如尼康黄）
                  </div>
                </div>
                <input
                  type="checkbox"
                  checked={settings.accentBar}
                  onChange={(e) => onUpdateSettings({ accentBar: e.target.checked })}
                  className="accent-amber-400 w-4 h-4"
                />
              </label>
            </section>
          </>
        )}

        {/* ================= TAB 4: SELECTABLE PARAMETERS & EXIF ================= */}
        {activeTab === 'exif' && (
          <>
            <section>
              <div className="flex items-center justify-between mb-2">
                <span className="text-[11px] font-semibold uppercase tracking-wider text-zinc-400">
                  显示哪些参数（自由开关）
                </span>
                <Sliders className="w-3.5 h-3.5 text-zinc-500" />
              </div>

              <div className="grid grid-cols-2 gap-1.5">
                {(
                  [
                    ['logo', '品牌 Logo'],
                    ['camera', '机身型号'],
                    ['lens', '镜头信息'],
                    ['focalLength', '焦段 (mm)'],
                    ['aperture', '光圈 (f/)'],
                    ['shutterSpeed', '快门速度'],
                    ['iso', '感光度 ISO'],
                    ['exposureBias', '曝光补偿 EV'],
                    ['dateTaken', '拍摄日期'],
                    ['customTitle', '作品标题'],
                    ['customSubtitle', '署名 / 地点'],
                  ] as Array<[keyof FrameSettings['fields'], string]>
                ).map(([fieldKey, label]) => {
                  const enabled = settings.fields[fieldKey];
                  return (
                    <button
                      key={fieldKey}
                      onClick={() => onUpdateFields({ [fieldKey]: !enabled })}
                      className={`flex items-center justify-between px-2.5 py-2 rounded-lg border text-[11px] transition ${
                        enabled
                          ? 'border-amber-400/60 bg-amber-400/10 text-zinc-100'
                          : 'border-white/6 bg-white/[0.015] text-zinc-500 hover:text-zinc-300'
                      }`}
                    >
                      <span>{label}</span>
                      <span
                        className={`w-4 h-4 rounded flex items-center justify-center ${
                          enabled ? 'bg-amber-400 text-zinc-950' : 'bg-white/8 text-transparent'
                        }`}
                      >
                        <Check className="w-3 h-3 stroke-[3]" />
                      </span>
                    </button>
                  );
                })}
              </div>

              <label className="mt-2.5 flex items-center justify-between p-2.5 rounded-xl bg-sky-500/8 border border-sky-400/20 cursor-pointer">
                <div>
                  <div className="text-sky-200 font-medium text-[11px]">
                    优先显示 35mm 等效焦段
                  </div>
                  <div className="text-[10px] text-zinc-400 mt-0.5">
                    手机照片显示 23mm / 70mm / 85mm 而非 6.9mm 物理焦距
                  </div>
                </div>
                <input
                  type="checkbox"
                  checked={settings.fields.prefer35mmFocal}
                  onChange={(e) =>
                    onUpdateFields({ prefer35mmFocal: e.target.checked })
                  }
                  className="accent-sky-400 w-4 h-4 shrink-0 ml-2"
                />
              </label>
            </section>

            {photo && (
              <section className="space-y-3 pt-1 border-t border-white/8">
                <div className="flex items-center justify-between">
                  <span className="text-[11px] font-semibold uppercase tracking-wider text-zinc-400">
                    当前照片参数微调 / 补全
                  </span>
                </div>

                <div className="flex flex-wrap gap-1.5">
                  <button
                    onClick={() =>
                      onUpdateExif({
                        make: 'Nikon',
                        model: 'Nikon Z6 II',
                        lens: 'NIKKOR Z 50mm f/1.8 S',
                      })
                    }
                    className="px-2 py-1 rounded-md bg-white/[0.04] border border-white/10 text-[10px] text-zinc-300 hover:border-amber-400/50 transition"
                  >
                    快填: Nikon Z6 II
                  </button>
                  <button
                    onClick={() =>
                      onUpdateExif({
                        make: 'Nikon',
                        model: 'Nikon Zf',
                        lens: 'NIKKOR Z 40mm f/2 (SE)',
                      })
                    }
                    className="px-2 py-1 rounded-md bg-white/[0.04] border border-white/10 text-[10px] text-zinc-300 hover:border-amber-400/50 transition"
                  >
                    快填: Nikon Zf
                  </button>
                  <button
                    onClick={() =>
                      onUpdateExif({
                        make: 'vivo',
                        model: 'vivo X200 Pro mini',
                        lens: 'ZEISS Vario-Tessar',
                      })
                    }
                    className="px-2 py-1 rounded-md bg-white/[0.04] border border-white/10 text-[10px] text-zinc-300 hover:border-sky-400/50 transition"
                  >
                    快填: vivo X200 Pro mini
                  </button>
                </div>

                <div className="grid grid-cols-2 gap-2">
                  <div className="col-span-2">
                    <label className="block text-[10px] text-zinc-500 mb-1">机身型号</label>
                    <input
                      type="text"
                      value={photo.exif.model}
                      onChange={(e) => onUpdateExif({ model: e.target.value })}
                      placeholder="例如 Nikon Z6 II / vivo X200 Pro mini"
                      className="w-full px-2.5 py-1.5 rounded-lg bg-[#0d0e12] border border-white/10 text-zinc-100 text-[11px] focus:border-amber-400/60 outline-none"
                    />
                  </div>

                  <div className="col-span-2">
                    <label className="block text-[10px] text-zinc-500 mb-1">镜头型号</label>
                    <input
                      type="text"
                      value={photo.exif.lens}
                      onChange={(e) => onUpdateExif({ lens: e.target.value })}
                      placeholder="例如 NIKKOR Z 50mm f/1.8 S / ZEISS Vario-Tessar"
                      className="w-full px-2.5 py-1.5 rounded-lg bg-[#0d0e12] border border-white/10 text-zinc-100 text-[11px] focus:border-amber-400/60 outline-none"
                    />
                  </div>

                  <div>
                    <label className="block text-[10px] text-zinc-500 mb-1">
                      {settings.fields.prefer35mmFocal ? '等效焦段 (35mm)' : '实际焦段'}
                    </label>
                    <input
                      type="text"
                      value={
                        settings.fields.prefer35mmFocal
                          ? photo.exif.focalLength35mm || photo.exif.focalLength
                          : photo.exif.focalLength
                      }
                      onChange={(e) =>
                        onUpdateExif(
                          settings.fields.prefer35mmFocal
                            ? { focalLength35mm: e.target.value }
                            : { focalLength: e.target.value }
                        )
                      }
                      placeholder="50mm"
                      className="w-full px-2.5 py-1.5 rounded-lg bg-[#0d0e12] border border-white/10 text-zinc-100 text-[11px] font-mono focus:border-amber-400/60 outline-none"
                    />
                  </div>

                  <div>
                    <label className="block text-[10px] text-zinc-500 mb-1">光圈</label>
                    <input
                      type="text"
                      value={photo.exif.aperture}
                      onChange={(e) => onUpdateExif({ aperture: e.target.value })}
                      placeholder="f/1.8"
                      className="w-full px-2.5 py-1.5 rounded-lg bg-[#0d0e12] border border-white/10 text-zinc-100 text-[11px] font-mono focus:border-amber-400/60 outline-none"
                    />
                  </div>

                  <div>
                    <label className="block text-[10px] text-zinc-500 mb-1">快门</label>
                    <input
                      type="text"
                      value={photo.exif.shutterSpeed}
                      onChange={(e) => onUpdateExif({ shutterSpeed: e.target.value })}
                      placeholder="1/250s"
                      className="w-full px-2.5 py-1.5 rounded-lg bg-[#0d0e12] border border-white/10 text-zinc-100 text-[11px] font-mono focus:border-amber-400/60 outline-none"
                    />
                  </div>

                  <div>
                    <label className="block text-[10px] text-zinc-500 mb-1">ISO</label>
                    <input
                      type="text"
                      value={photo.exif.iso}
                      onChange={(e) => onUpdateExif({ iso: e.target.value })}
                      placeholder="ISO 100"
                      className="w-full px-2.5 py-1.5 rounded-lg bg-[#0d0e12] border border-white/10 text-zinc-100 text-[11px] font-mono focus:border-amber-400/60 outline-none"
                    />
                  </div>

                  <div>
                    <label className="block text-[10px] text-zinc-500 mb-1">曝光补偿</label>
                    <input
                      type="text"
                      value={photo.exif.exposureBias}
                      onChange={(e) => onUpdateExif({ exposureBias: e.target.value })}
                      placeholder="-0.3 EV"
                      className="w-full px-2.5 py-1.5 rounded-lg bg-[#0d0e12] border border-white/10 text-zinc-100 text-[11px] font-mono focus:border-amber-400/60 outline-none"
                    />
                  </div>

                  <div>
                    <label className="block text-[10px] text-zinc-500 mb-1">拍摄日期</label>
                    <input
                      type="text"
                      value={photo.exif.dateTaken}
                      onChange={(e) =>
                        onUpdateExif({ dateTaken: e.target.value, rawDate: null })
                      }
                      placeholder="2026.12.13"
                      className="w-full px-2.5 py-1.5 rounded-lg bg-[#0d0e12] border border-white/10 text-zinc-100 text-[11px] font-mono focus:border-amber-400/60 outline-none"
                    />
                  </div>

                  <div className="col-span-2">
                    <label className="block text-[10px] text-zinc-500 mb-1">
                      作品标题（开启「作品标题」后显示）
                    </label>
                    <input
                      type="text"
                      value={photo.exif.customTitle}
                      onChange={(e) => onUpdateExif({ customTitle: e.target.value })}
                      placeholder="例如 雨夜蓝调 · 街头"
                      className="w-full px-2.5 py-1.5 rounded-lg bg-[#0d0e12] border border-white/10 text-zinc-100 text-[11px] focus:border-amber-400/60 outline-none"
                    />
                  </div>

                  <div className="col-span-2">
                    <label className="block text-[10px] text-zinc-500 mb-1">
                      个人署名 / 地点 / 备注（开启「署名」后显示）
                    </label>
                    <input
                      type="text"
                      value={photo.exif.customSubtitle}
                      onChange={(e) => onUpdateExif({ customSubtitle: e.target.value })}
                      placeholder="例如 © ChenXZ · Shanghai"
                      className="w-full px-2.5 py-1.5 rounded-lg bg-[#0d0e12] border border-white/10 text-zinc-100 text-[11px] focus:border-amber-400/60 outline-none"
                    />
                  </div>
                </div>
              </section>
            )}
          </>
        )}
      </div>
    </aside>
  );
};
