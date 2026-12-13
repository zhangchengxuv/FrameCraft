import React, { useRef, useState } from 'react';
import {
  Frame,
  RotateCcw,
  Sliders,
  Sparkles,
  Stamp,
  Upload,
} from 'lucide-react';
import type {
  FrameSettings,
  PhotoItem,
  WatermarkCategory,
  WatermarkColorMode,
  WatermarkPosition,
  WatermarkSettings,
  WatermarkStyle,
} from '../types/frame';

interface WatermarkStudioPanelProps {
  photo: PhotoItem | null;
  settings: FrameSettings;
  isPerPhotoScope: boolean;
  hasCustomOverride: boolean;
  onToggleScope: (perPhoto: boolean) => void;
  onClearOverride: () => void;
  onUpdateSettings: (patch: Partial<FrameSettings>) => void;
  onUpdateWatermark: (patch: Partial<WatermarkSettings>) => void;
  onSwitchToFrame: () => void;
}

interface WatermarkCardDef {
  id: WatermarkStyle;
  category: WatermarkCategory;
  label: string;
  desc: string;
  badge: string;
  defaultPos?: WatermarkPosition;
}

const WATERMARK_CATALOG: WatermarkCardDef[] = [
  // === 手机大厂经典水印 ===
  {
    id: 'shot-on-brand',
    category: 'phone',
    label: '手机大厂 Shot on',
    desc: '官方矢量标 + 机型 + 参数',
    badge: 'vivo / 小米',
    defaultPos: 'bottom-left',
  },
  {
    id: 'xmage-badge',
    category: 'phone',
    label: 'XMAGE 旗舰角标',
    desc: '克制红/蓝/黄标 + 单行参数',
    badge: '华为 / 旗舰',
    defaultPos: 'bottom-left',
  },
  {
    id: 'hasselblad-xpan',
    category: 'phone',
    label: '哈苏 / 徕卡色条标',
    desc: '彩色竖条 + 双行硬核参数',
    badge: 'OPPO / 徕卡',
    defaultPos: 'bottom-left',
  },
  {
    id: 'live-capsule',
    category: 'phone',
    label: '实况磨砂胶囊标',
    desc: '半透明圆角毛玻璃参数胶囊',
    badge: 'Live 实况',
    defaultPos: 'bottom-center',
  },

  // === 摄影图库与版权水印 ===
  {
    id: 'gallery-500px',
    category: 'gallery',
    label: '500px / 图虫版权标',
    desc: '极简光圈图标 + 摄影师署名',
    badge: '摄影社区',
    defaultPos: 'bottom-right',
  },
  {
    id: 'stock-vcg',
    category: 'gallery',
    label: '视觉中国 / 图库防盗',
    desc: '商用版权编号框 + 斜向细线',
    badge: '商用图库',
    defaultPos: 'center',
  },
  {
    id: 'natgeo-badge',
    category: 'gallery',
    label: '国家地理黄框标',
    desc: '经典纪实黄框 + 档案署名',
    badge: '国家地理',
    defaultPos: 'bottom-left',
  },
  {
    id: 'magnum-credit',
    category: 'gallery',
    label: '马格南纪实档案',
    desc: '底片编号 + 出版等宽署名',
    badge: '马格南',
    defaultPos: 'bottom-right',
  },

  // === 艺术与东方署名 ===
  {
    id: 'calligraphy',
    category: 'artistic',
    label: '手写花体签名',
    desc: '英文花体 / 中文毛笔行书',
    badge: '艺术手写',
    defaultPos: 'bottom-right',
  },
  {
    id: 'cinnabar-seal',
    category: 'artistic',
    label: '中式朱砂闲章',
    desc: '1-4字古法印章 · 阴/阳文',
    badge: '国风印章',
    defaultPos: 'bottom-right',
  },
  {
    id: 'vertical-poem',
    category: 'artistic',
    label: '东方竖排题款',
    desc: '竖排诗意书法 + 迷你朱砂印',
    badge: '东方美学',
    defaultPos: 'top-right',
  },
  {
    id: 'studio-stamp',
    category: 'artistic',
    label: '圆形摄影印戳',
    desc: '双环弧形排字 + 居中徽章',
    badge: '影展印戳',
    defaultPos: 'bottom-right',
  },
  {
    id: 'film-date-stamp',
    category: 'artistic',
    label: '胶片日期红戳',
    desc: '90年代石英荧光红字日期',
    badge: '胶片复古',
    defaultPos: 'bottom-right',
  },
  {
    id: 'minimal-mark',
    category: 'artistic',
    label: '极简画册角标',
    desc: '宽字距出版风 + 极细引导线',
    badge: '极简',
    defaultPos: 'bottom-right',
  },
  {
    id: 'custom-image',
    category: 'artistic',
    label: '自定义签名图',
    desc: '上传透明 PNG / SVG 签名',
    badge: '自定义',
    defaultPos: 'bottom-right',
  },
];

const WATERMARK_CATEGORIES: Array<{ id: 'all' | WatermarkCategory; label: string }> = [
  { id: 'all', label: '全部 15' },
  { id: 'phone', label: '手机大厂' },
  { id: 'gallery', label: '摄影图库' },
  { id: 'artistic', label: '艺术署名' },
];

const WATERMARK_POSITIONS: Array<{ id: WatermarkPosition; label: string }> = [
  { id: 'top-left', label: '左上角' },
  { id: 'top-right', label: '右上角' },
  { id: 'bottom-left', label: '左下角' },
  { id: 'bottom-center', label: '正下方' },
  { id: 'bottom-right', label: '右下角' },
  { id: 'center', label: '正中央' },
  { id: 'tiled', label: '全图轻柔斜向平铺（防盗）' },
];

export const WatermarkStudioPanel: React.FC<WatermarkStudioPanelProps> = ({
  settings,
  isPerPhotoScope,
  hasCustomOverride,
  onToggleScope,
  onClearOverride,
  onUpdateSettings,
  onUpdateWatermark,
  onSwitchToFrame,
}) => {
  const [subTab, setSubTab] = useState<'styles' | 'adjust'>('styles');
  const [cat, setCat] = useState<'all' | WatermarkCategory>('all');
  const wmFileInputRef = useRef<HTMLInputElement>(null);

  const wm = settings.watermark;

  const handleCustomWatermarkUpload = (e: React.ChangeEvent<HTMLInputElement>) => {
    const file = e.target.files?.[0];
    if (!file) return;
    const reader = new FileReader();
    reader.onload = () => {
      if (typeof reader.result === 'string') {
        onUpdateWatermark({
          enabled: true,
          style: 'custom-image',
          customImageUrl: reader.result,
        });
      }
    };
    reader.readAsDataURL(file);
    e.target.value = '';
  };

  return (
    <aside className="w-[330px] xl:w-[376px] shrink-0 h-full border-l border-white/8 bg-[#131519] flex flex-col select-none">
      <input
        ref={wmFileInputRef}
        type="file"
        accept="image/png,image/svg+xml,image/webp"
        onChange={handleCustomWatermarkUpload}
        className="hidden"
      />

      {/* Scope bar */}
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
            全局统一水印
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
            title="恢复跟随全局设置"
            className="p-1.5 rounded-lg text-zinc-400 hover:text-amber-300 hover:bg-white/6 transition"
          >
            <RotateCcw className="w-3.5 h-3.5" />
          </button>
        )}
      </div>

      {/* Mode pairing bar: Pure Watermark vs Border + Watermark */}
      <div className="px-3.5 py-2.5 border-b border-white/8 bg-[#101216] space-y-2">
        <div className="flex items-center justify-between">
          <div className="flex items-center gap-1.5">
            <Stamp className="w-3.5 h-3.5 text-amber-400" />
            <span className="text-xs font-semibold text-white">艺术水印开关</span>
          </div>
          <button
            onClick={() => onUpdateWatermark({ enabled: !wm.enabled })}
            className={`w-10 h-5.5 rounded-full p-0.5 transition ${
              wm.enabled ? 'bg-amber-400' : 'bg-white/15'
            }`}
          >
            <div
              className={`w-4.5 h-4.5 rounded-full bg-zinc-950 transition-transform ${
                wm.enabled ? 'translate-x-4.5' : 'translate-x-0'
              }`}
            />
          </button>
        </div>

        <div className="grid grid-cols-2 gap-1.5 text-[11px]">
          <button
            onClick={() => onUpdateSettings({ frameEnabled: false })}
            className={`py-1.5 px-2 rounded-lg border transition font-medium ${
              !settings.frameEnabled
                ? 'border-sky-400/70 bg-sky-500/15 text-sky-200'
                : 'border-white/8 bg-white/[0.02] text-zinc-400 hover:text-zinc-200'
            }`}
          >
            仅纯水印（无边框）
          </button>
          <button
            onClick={() => onUpdateSettings({ frameEnabled: true })}
            className={`py-1.5 px-2 rounded-lg border transition font-medium flex items-center justify-center gap-1 ${
              settings.frameEnabled
                ? 'border-amber-400/70 bg-amber-400/12 text-amber-200'
                : 'border-white/8 bg-white/[0.02] text-zinc-400 hover:text-zinc-200'
            }`}
          >
            <Frame className="w-3 h-3" />
            叠加当前边框
          </button>
        </div>
      </div>

      {/* Sub-tabs inside Watermark Studio */}
      <div className="grid grid-cols-2 border-b border-white/8 bg-[#101216] px-2 pt-1 gap-1">
        <button
          onClick={() => setSubTab('styles')}
          className={`flex items-center justify-center gap-1.5 py-2 rounded-t-lg text-[11px] font-medium border-b-2 transition ${
            subTab === 'styles'
              ? 'border-amber-400 text-amber-300 bg-white/[0.03]'
              : 'border-transparent text-zinc-400 hover:text-zinc-200'
          }`}
        >
          <Sparkles className="w-3.5 h-3.5" />
          款式与内容 (15)
        </button>
        <button
          onClick={() => setSubTab('adjust')}
          className={`flex items-center justify-center gap-1.5 py-2 rounded-t-lg text-[11px] font-medium border-b-2 transition ${
            subTab === 'adjust'
              ? 'border-amber-400 text-amber-300 bg-white/[0.03]'
              : 'border-transparent text-zinc-400 hover:text-zinc-200'
          }`}
        >
          <Sliders className="w-3.5 h-3.5" />
          落点与精细调节
        </button>
      </div>

      {/* Scrollable Body */}
      <div className="flex-1 overflow-y-auto px-4 py-4 space-y-5 text-xs">
        {subTab === 'styles' && (
          <>
            {/* Category Filter + Upload */}
            <section>
              <div className="flex items-center justify-between mb-2">
                <span className="text-[11px] font-semibold uppercase tracking-wider text-zinc-400">
                  手机大厂 · 摄影图库 · 艺术署名
                </span>
                <button
                  onClick={() => wmFileInputRef.current?.click()}
                  className="flex items-center gap-1 text-[10px] text-amber-300 hover:text-amber-200"
                >
                  <Upload className="w-3 h-3" />
                  上传签名
                </button>
              </div>

              <div className="flex flex-wrap gap-1 mb-2.5">
                {WATERMARK_CATEGORIES.map((c) => (
                  <button
                    key={c.id}
                    onClick={() => setCat(c.id)}
                    className={`px-2 py-1 rounded-md text-[10px] font-medium transition ${
                      cat === c.id
                        ? 'bg-amber-400/20 text-amber-200 border border-amber-400/40'
                        : 'bg-white/[0.03] text-zinc-400 border border-white/6 hover:text-zinc-200'
                    }`}
                  >
                    {c.label}
                  </button>
                ))}
              </div>

              <div className="grid grid-cols-2 gap-1.5">
                {WATERMARK_CATALOG.filter((w) => cat === 'all' || w.category === cat).map(
                  (item) => {
                    const active = wm.enabled && wm.style === item.id;
                    return (
                      <button
                        key={item.id}
                        onClick={() => {
                          if (item.id === 'custom-image' && !wm.customImageUrl) {
                            wmFileInputRef.current?.click();
                            return;
                          }
                          const patch: Partial<WatermarkSettings> = {
                            enabled: true,
                            style: item.id,
                          };
                          if (item.defaultPos && wm.position !== 'tiled') {
                            patch.position = item.defaultPos;
                          }
                          if (
                            item.id === 'cinnabar-seal' &&
                            !/[\u4e00-\u9fff]/.test(wm.text)
                          ) {
                            patch.text = '光影印记';
                          } else if (
                            item.id === 'vertical-poem' &&
                            !/[\u4e00-\u9fff]/.test(wm.text)
                          ) {
                            patch.text = '一念光影';
                            patch.subtext = '印';
                          }
                          onUpdateWatermark(patch);
                        }}
                        className={`p-2.5 rounded-xl border text-left transition ${
                          active
                            ? 'border-amber-400/80 bg-amber-400/12 text-white'
                            : 'border-white/8 bg-white/[0.02] text-zinc-300 hover:border-white/20'
                        }`}
                      >
                        <div className="flex items-center justify-between gap-1 mb-0.5">
                          <span className="font-semibold text-[11px] truncate">
                            {item.label}
                          </span>
                        </div>
                        <div className="text-[9.5px] opacity-65 truncate">{item.desc}</div>
                        <div className="mt-1.5">
                          <span className="text-[9px] px-1.5 py-0.5 rounded bg-white/[0.06] text-zinc-400">
                            {item.badge}
                          </span>
                        </div>
                      </button>
                    );
                  }
                )}
              </div>
            </section>

            {/* Watermark Copy / Content */}
            {wm.style !== 'custom-image' && (
              <section className="space-y-2.5 pt-1 border-t border-white/8">
                <div className="text-[11px] font-semibold uppercase tracking-wider text-zinc-400">
                  水印文案与灵感快填
                </div>
                <div className="space-y-2">
                  <div>
                    <label className="block text-[10px] text-zinc-500 mb-1">
                      {wm.style === 'film-date-stamp'
                        ? '日期文字（留空自动读取 EXIF 拍摄日期）'
                        : wm.style === 'cinnabar-seal'
                          ? '印章文字（建议 1-4 字，如：光影印记 / 陈氏）'
                          : wm.style === 'shot-on-brand' ||
                              wm.style === 'xmage-badge' ||
                              wm.style === 'hasselblad-xpan' ||
                              wm.style === 'live-capsule'
                            ? '自定义机型 / 署名（默认自动读取 EXIF 机型与参数）'
                            : '主署名 / 版权名 / 题款文字'}
                    </label>
                    <input
                      type="text"
                      value={wm.text}
                      onChange={(e) =>
                        onUpdateWatermark({ enabled: true, text: e.target.value })
                      }
                      placeholder="例如 ChenXZ / 陈小舟 / 光影纪行"
                      className="w-full px-2.5 py-1.5 rounded-lg bg-[#0d0e12] border border-white/10 text-zinc-100 text-[11px] focus:border-amber-400/60 outline-none"
                    />
                  </div>

                  {wm.style !== 'cinnabar-seal' && wm.style !== 'film-date-stamp' && (
                    <div>
                      <label className="block text-[10px] text-zinc-500 mb-1">
                        {wm.style === 'vertical-poem'
                          ? '末尾朱砂小印单字（例如：印 / 摄 / 藏）'
                          : wm.style === 'gallery-500px'
                            ? '图库平台 / 个人主页（如 500px · TUCHONG）'
                            : '副标 / 年份 / 地点（留空自动填充参数或日期）'}
                      </label>
                      <input
                        type="text"
                        value={wm.subtext}
                        onChange={(e) =>
                          onUpdateWatermark({ enabled: true, subtext: e.target.value })
                        }
                        placeholder="PHOTOGRAPHY · 2026"
                        className="w-full px-2.5 py-1.5 rounded-lg bg-[#0d0e12] border border-white/10 text-zinc-100 text-[11px] focus:border-amber-400/60 outline-none"
                      />
                    </div>
                  )}
                </div>

                {/* Quick copy ideas */}
                <div className="flex flex-wrap gap-1.5">
                  {[
                    { label: 'ChenXZ', sub: 'PHOTOGRAPHY · 2026' },
                    { label: '陈小舟', sub: '500px · TUCHONG' },
                    { label: '光影印记', sub: '印' },
                    { label: '一念山海', sub: '藏' },
                    { label: '秋日私语', sub: '摄' },
                  ].map((idea) => (
                    <button
                      key={idea.label}
                      onClick={() =>
                        onUpdateWatermark({
                          enabled: true,
                          text: idea.label,
                          subtext: idea.sub,
                        })
                      }
                      className="px-2 py-1 rounded-md bg-white/[0.04] border border-white/8 text-[10px] text-zinc-300 hover:border-amber-400/50 transition"
                    >
                      {idea.label}
                    </button>
                  ))}
                </div>

                {wm.style === 'cinnabar-seal' && (
                  <div className="grid grid-cols-2 gap-2 pt-1">
                    <button
                      onClick={() => onUpdateWatermark({ enabled: true, sealStyle: 'filled' })}
                      className={`py-1.5 rounded-lg border text-[11px] transition ${
                        wm.sealStyle === 'filled'
                          ? 'border-red-400/70 bg-red-500/15 text-red-200'
                          : 'border-white/8 bg-white/[0.02] text-zinc-400'
                      }`}
                    >
                      白文朱底（阴文）
                    </button>
                    <button
                      onClick={() => onUpdateWatermark({ enabled: true, sealStyle: 'outline' })}
                      className={`py-1.5 rounded-lg border text-[11px] transition ${
                        wm.sealStyle === 'outline'
                          ? 'border-red-400/70 bg-red-500/15 text-red-200'
                          : 'border-white/8 bg-white/[0.02] text-zinc-400'
                      }`}
                    >
                      朱文透底（阳文）
                    </button>
                  </div>
                )}

                {(wm.style === 'shot-on-brand' || wm.style === 'live-capsule') && (
                  <div className="p-2.5 rounded-xl bg-white/[0.02] border border-white/6 flex items-center justify-between text-[10.5px] text-zinc-400">
                    <span>品牌标与 EXIF 跟随「艺术边框」Logo / EXIF 配置</span>
                    <button
                      onClick={onSwitchToFrame}
                      className="text-amber-300 hover:text-amber-200 shrink-0 ml-2 underline underline-offset-2"
                    >
                      去切换 Logo
                    </button>
                  </div>
                )}
              </section>
            )}
          </>
        )}

        {subTab === 'adjust' && (
          <>
            {/* Placement */}
            <section>
              <div className="text-[11px] font-semibold uppercase tracking-wider text-zinc-400 mb-2">
                水印落点位置
              </div>
              <div className="grid grid-cols-3 gap-1.5">
                {WATERMARK_POSITIONS.map((pos) => {
                  const active = wm.position === pos.id;
                  return (
                    <button
                      key={pos.id}
                      onClick={() => onUpdateWatermark({ enabled: true, position: pos.id })}
                      className={`py-2 px-2 rounded-lg border text-[11px] transition ${
                        pos.id === 'tiled' ? 'col-span-3' : ''
                      } ${
                        active
                          ? 'border-amber-400/80 bg-amber-400/12 text-amber-200 font-medium'
                          : 'border-white/8 bg-white/[0.02] text-zinc-400 hover:border-white/20'
                      }`}
                    >
                      {pos.label}
                    </button>
                  );
                })}
              </div>
            </section>

            {/* Color Mode */}
            {wm.style !== 'custom-image' && (
              <section className="space-y-2">
                <div className="flex items-center justify-between">
                  <span className="text-[11px] font-semibold uppercase tracking-wider text-zinc-400">
                    水印色彩（支持智能局部反色）
                  </span>
                  <label className="flex items-center gap-1 text-[10px] text-zinc-400 cursor-pointer">
                    <input
                      type="color"
                      value={wm.customColor}
                      onChange={(e) =>
                        onUpdateWatermark({
                          enabled: true,
                          colorMode: 'custom',
                          customColor: e.target.value,
                        })
                      }
                      className="w-4.5 h-4.5 rounded border-0 bg-transparent cursor-pointer"
                    />
                    自选
                  </label>
                </div>
                <div className="grid grid-cols-5 gap-1.5">
                  {(
                    [
                      ['auto', '智能反色'],
                      ['white', '柔白'],
                      ['black', '墨黑'],
                      ['gold', '鎏金'],
                      ['cinnabar', '朱砂'],
                    ] as Array<[WatermarkColorMode, string]>
                  ).map(([mode, label]) => (
                    <button
                      key={mode}
                      onClick={() => onUpdateWatermark({ enabled: true, colorMode: mode })}
                      className={`py-1.5 rounded-lg border text-[10.5px] transition ${
                        wm.colorMode === mode
                          ? 'border-amber-400/80 bg-amber-400/12 text-amber-200 font-medium'
                          : 'border-white/8 bg-white/[0.02] text-zinc-400 hover:border-white/20'
                      }`}
                    >
                      {label}
                    </button>
                  ))}
                </div>
              </section>
            )}

            {/* Sliders */}
            <section className="space-y-3.5">
              <div>
                <div className="flex justify-between text-[11px] text-zinc-400 mb-1">
                  <span>水印视觉大小</span>
                  <span className="font-mono text-zinc-200">{Math.round(wm.scale * 100)}%</span>
                </div>
                <input
                  type="range"
                  min={0.5}
                  max={2.0}
                  step={0.05}
                  value={wm.scale}
                  onChange={(e) =>
                    onUpdateWatermark({ enabled: true, scale: parseFloat(e.target.value) })
                  }
                  className="w-full studio-slider"
                />
              </div>

              <div>
                <div className="flex justify-between text-[11px] text-zinc-400 mb-1">
                  <span>不透明度</span>
                  <span className="font-mono text-zinc-200">
                    {Math.round(wm.opacity * 100)}%
                  </span>
                </div>
                <input
                  type="range"
                  min={0.12}
                  max={1.0}
                  step={0.02}
                  value={wm.opacity}
                  onChange={(e) =>
                    onUpdateWatermark({ enabled: true, opacity: parseFloat(e.target.value) })
                  }
                  className="w-full studio-slider"
                />
              </div>

              <div>
                <div className="flex justify-between text-[11px] text-zinc-400 mb-1">
                  <span>距画幅边缘留白</span>
                  <span className="font-mono text-zinc-200">
                    {Math.round(wm.margin * 100)}%
                  </span>
                </div>
                <input
                  type="range"
                  min={0.015}
                  max={0.14}
                  step={0.005}
                  value={wm.margin}
                  onChange={(e) =>
                    onUpdateWatermark({ enabled: true, margin: parseFloat(e.target.value) })
                  }
                  className="w-full studio-slider"
                />
              </div>

              <div>
                <div className="flex justify-between text-[11px] text-zinc-400 mb-1">
                  <span>艺术微旋转角度</span>
                  <span className="font-mono text-zinc-200">{wm.rotation}°</span>
                </div>
                <input
                  type="range"
                  min={-25}
                  max={25}
                  step={1}
                  value={wm.rotation}
                  onChange={(e) =>
                    onUpdateWatermark({
                      enabled: true,
                      rotation: parseInt(e.target.value, 10),
                    })
                  }
                  className="w-full studio-slider"
                />
              </div>

              <label className="flex items-center justify-between p-2.5 rounded-xl bg-white/[0.02] border border-white/6 cursor-pointer">
                <div>
                  <div className="text-zinc-200 font-medium text-[11px]">柔和光学投影</div>
                  <div className="text-[10px] text-zinc-500">
                    在复杂画面纹理上提升文字清晰度
                  </div>
                </div>
                <input
                  type="checkbox"
                  checked={wm.dropShadow}
                  onChange={(e) =>
                    onUpdateWatermark({ enabled: true, dropShadow: e.target.checked })
                  }
                  className="accent-amber-400 w-4 h-4"
                />
              </label>
            </section>
          </>
        )}
      </div>
    </aside>
  );
};
