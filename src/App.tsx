import React, { useCallback, useEffect, useMemo, useRef, useState } from 'react';
import {
  Aperture,
  Download,
  Eye,
  FolderPlus,
  Frame,
  Image as ImageIcon,
  Layers,
  Sparkles,
  Stamp,
  Trash2,
  Wand2,
} from 'lucide-react';
import { ExportModal } from './components/ExportModal';
import { InspectorPanel } from './components/InspectorPanel';
import { WatermarkStudioPanel } from './components/WatermarkStudioPanel';
import { DEFAULT_SETTINGS, GENRE_PRESETS } from './data/presets';
import type {
  ExifData,
  ExportOptions,
  FrameSettings,
  PhotoItem,
  StudioMode,
} from './types/frame';
import { renderFramedPhoto } from './utils/canvasRenderer';
import { generateDemoPhotos } from './utils/demoPhotos';
import { detectBrandLogo, parsePhotoExif } from './utils/exifParser';
import {
  exportBatchZip,
  exportSinglePhoto,
  resolvePhotoSettings,
} from './utils/exportHelper';
import {
  analyzeImageTone,
  classifyAspectBucket,
  describeAspectBucket,
  formatRatioApprox,
} from './utils/imageAnalyzer';

const STORAGE_KEY = 'framecraft_global_settings_v4';

function loadSavedSettings(): FrameSettings {
  try {
    const raw = localStorage.getItem(STORAGE_KEY);
    if (!raw) return DEFAULT_SETTINGS;
    const parsed = JSON.parse(raw) as Partial<FrameSettings>;
    return {
      ...DEFAULT_SETTINGS,
      ...parsed,
      fields: {
        ...DEFAULT_SETTINGS.fields,
        ...(parsed.fields || {}),
      },
      watermark: {
        ...DEFAULT_SETTINGS.watermark,
        ...(parsed.watermark || {}),
      },
    };
  } catch {
    return DEFAULT_SETTINGS;
  }
}

export default function App() {
  const [studioMode, setStudioMode] = useState<StudioMode>('frame');
  const [photos, setPhotos] = useState<PhotoItem[]>([]);
  const [selectedId, setSelectedId] = useState<string | null>(null);
  const [globalSettings, setGlobalSettings] = useState<FrameSettings>(loadSavedSettings);
  const [isPerPhotoScope, setIsPerPhotoScope] = useState(false);
  const [showOriginal, setShowOriginal] = useState(false);
  const [isDragging, setIsDragging] = useState(false);

  // Live render metadata
  const [renderMeta, setRenderMeta] = useState<{
    canvasWidth: number;
    canvasHeight: number;
    adaptationNote: string | null;
  }>({ canvasWidth: 0, canvasHeight: 0, adaptationNote: null });

  // Export modal state
  const [exportModalOpen, setExportModalOpen] = useState(false);
  const [exportMode, setExportMode] = useState<'single' | 'batch'>('single');
  const [exportOptions, setExportOptions] = useState<ExportOptions>({
    format: 'image/jpeg',
    quality: 0.95,
    maxLongEdge: 0,
    filenameSuffix: '_framed',
  });
  const [isExporting, setIsExporting] = useState(false);
  const [exportProgress, setExportProgress] = useState('');
  const [toastMsg, setToastMsg] = useState<string | null>(null);

  const canvasRef = useRef<HTMLCanvasElement>(null);
  const fileInputRef = useRef<HTMLInputElement>(null);
  const renderTokenRef = useRef(0);

  const showToast = useCallback((msg: string) => {
    setToastMsg(msg);
    setTimeout(() => {
      setToastMsg((prev) => (prev === msg ? null : prev));
    }, 2800);
  }, []);

  // Persist global settings (excluding huge custom data URLs if any)
  useEffect(() => {
    try {
      const toSave = {
        ...globalSettings,
        customLogoDataUrl:
          globalSettings.customLogoDataUrl && globalSettings.customLogoDataUrl.length < 150000
            ? globalSettings.customLogoDataUrl
            : null,
        watermark: {
          ...globalSettings.watermark,
          customImageUrl:
            globalSettings.watermark.customImageUrl &&
            globalSettings.watermark.customImageUrl.length < 150000
              ? globalSettings.watermark.customImageUrl
              : null,
        },
      };
      localStorage.setItem(STORAGE_KEY, JSON.stringify(toSave));
    } catch {
      // ignore storage quota errors
    }
  }, [globalSettings]);

  // Load built-in multi-ratio Nikon & vivo X200 Pro mini demo set on initial mount
  useEffect(() => {
    let active = true;
    generateDemoPhotos().then((demos) => {
      if (!active) return;
      setPhotos(demos);
      setSelectedId(demos[0]?.id ?? null);
    });
    return () => {
      active = false;
    };
  }, []);

  const currentPhoto = useMemo(
    () => photos.find((p) => p.id === selectedId) ?? photos[0] ?? null,
    [photos, selectedId]
  );

  const effectiveSettings = useMemo(() => {
    if (!currentPhoto) return globalSettings;
    return resolvePhotoSettings(globalSettings, currentPhoto);
  }, [globalSettings, currentPhoto]);

  // Trigger live canvas rendering whenever active photo or settings change
  useEffect(() => {
    if (!currentPhoto || !canvasRef.current) return;
    const token = ++renderTokenRef.current;

    renderFramedPhoto(canvasRef.current, currentPhoto, effectiveSettings, 1920).then((res) => {
      if (token !== renderTokenRef.current) return;
      setRenderMeta({
        canvasWidth: res.layout.canvasWidth,
        canvasHeight: res.layout.canvasHeight,
        adaptationNote: res.layout.adaptationNote,
      });
    });
  }, [currentPhoto, effectiveSettings]);

  // Keyboard shortcuts: Left/Right to browse, hold Space to compare original
  useEffect(() => {
    const isInputFocused = () => {
      const tag = document.activeElement?.tagName;
      return tag === 'INPUT' || tag === 'TEXTAREA' || tag === 'SELECT';
    };

    const onKeyDown = (e: KeyboardEvent) => {
      if (isInputFocused() || exportModalOpen) return;
      if (e.code === 'Space') {
        e.preventDefault();
        setShowOriginal(true);
      } else if (e.key === 'ArrowRight' || e.key === 'ArrowDown') {
        if (photos.length <= 1 || !currentPhoto) return;
        e.preventDefault();
        const idx = photos.findIndex((p) => p.id === currentPhoto.id);
        setSelectedId(photos[(idx + 1) % photos.length].id);
      } else if (e.key === 'ArrowLeft' || e.key === 'ArrowUp') {
        if (photos.length <= 1 || !currentPhoto) return;
        e.preventDefault();
        const idx = photos.findIndex((p) => p.id === currentPhoto.id);
        setSelectedId(photos[(idx - 1 + photos.length) % photos.length].id);
      }
    };

    const onKeyUp = (e: KeyboardEvent) => {
      if (e.code === 'Space') setShowOriginal(false);
    };

    window.addEventListener('keydown', onKeyDown);
    window.addEventListener('keyup', onKeyUp);
    return () => {
      window.removeEventListener('keydown', onKeyDown);
      window.removeEventListener('keyup', onKeyUp);
    };
  }, [photos, currentPhoto, exportModalOpen]);

  // Load user-imported image files
  const importFiles = useCallback(
    async (fileList: FileList | File[]) => {
      const files = Array.from(fileList).filter((f) => f.type.startsWith('image/'));
      if (files.length === 0) {
        showToast('请选择图片文件 (JPEG / PNG / WebP)');
        return;
      }

      const loaded: PhotoItem[] = [];
      for (const file of files) {
        try {
          const objectUrl = URL.createObjectURL(file);
          const img = await new Promise<HTMLImageElement>((resolve, reject) => {
            const el = new Image();
            el.onload = () => resolve(el);
            el.onerror = reject;
            el.src = objectUrl;
          });

          const { exif, detectedLogoId } = await parsePhotoExif(file);
          const width = img.naturalWidth;
          const height = img.naturalHeight;
          const aspectBucket = classifyAspectBucket(width, height);
          const toneProfile = analyzeImageTone(img, aspectBucket, exif.make);

          loaded.push({
            id: `${Date.now()}_${Math.random().toString(36).slice(2, 8)}`,
            name: file.name,
            file,
            objectUrl,
            image: img,
            width,
            height,
            aspectRatio: width / Math.max(1, height),
            aspectBucket,
            exif,
            detectedLogoId,
            toneProfile,
            customSettings: null,
            isDemo: false,
          });
        } catch {
          // skip unreadable file
        }
      }

      if (loaded.length > 0) {
        setPhotos((prev) => {
          // Replace demo placeholders automatically on first real photo upload
          const onlyDemos = prev.length > 0 && prev.every((p) => p.isDemo);
          return onlyDemos ? loaded : [...prev, ...loaded];
        });
        setSelectedId(loaded[0].id);
        showToast(`已导入 ${loaded.length} 张照片并完成 EXIF 与影调分析`);
      }
    },
    [showToast]
  );

  // Settings updaters (respecting Global vs Current Photo Override scope)
  const handleUpdateSettings = useCallback(
    (patch: Partial<FrameSettings>) => {
      if (isPerPhotoScope && currentPhoto) {
        setPhotos((prev) =>
          prev.map((p) =>
            p.id === currentPhoto.id
              ? {
                  ...p,
                  customSettings: {
                    ...(p.customSettings || {}),
                    ...patch,
                    fields: patch.fields
                      ? {
                          ...(p.customSettings?.fields || globalSettings.fields),
                          ...patch.fields,
                        }
                      : p.customSettings?.fields,
                    watermark: patch.watermark
                      ? {
                          ...(p.customSettings?.watermark || globalSettings.watermark),
                          ...patch.watermark,
                        }
                      : p.customSettings?.watermark,
                  },
                }
              : p
          )
        );
      } else {
        setGlobalSettings((prev) => ({
          ...prev,
          ...patch,
          fields: patch.fields ? { ...prev.fields, ...patch.fields } : prev.fields,
          watermark: patch.watermark
            ? { ...prev.watermark, ...patch.watermark }
            : prev.watermark,
        }));
      }
    },
    [isPerPhotoScope, currentPhoto, globalSettings.fields, globalSettings.watermark]
  );

  const handleUpdateFields = useCallback(
    (patch: Partial<FrameSettings['fields']>) => {
      if (isPerPhotoScope && currentPhoto) {
        setPhotos((prev) =>
          prev.map((p) =>
            p.id === currentPhoto.id
              ? {
                  ...p,
                  customSettings: {
                    ...(p.customSettings || {}),
                    fields: {
                      ...globalSettings.fields,
                      ...(p.customSettings?.fields || {}),
                      ...patch,
                    },
                  },
                }
              : p
          )
        );
      } else {
        setGlobalSettings((prev) => ({
          ...prev,
          fields: { ...prev.fields, ...patch },
        }));
      }
    },
    [isPerPhotoScope, currentPhoto, globalSettings.fields]
  );

  const handleUpdateWatermark = useCallback(
    (patch: Partial<FrameSettings['watermark']>) => {
      if (isPerPhotoScope && currentPhoto) {
        setPhotos((prev) =>
          prev.map((p) =>
            p.id === currentPhoto.id
              ? {
                  ...p,
                  customSettings: {
                    ...(p.customSettings || {}),
                    watermark: {
                      ...globalSettings.watermark,
                      ...(p.customSettings?.watermark || {}),
                      ...patch,
                    },
                  },
                }
              : p
          )
        );
      } else {
        setGlobalSettings((prev) => ({
          ...prev,
          watermark: { ...prev.watermark, ...patch },
        }));
      }
    },
    [isPerPhotoScope, currentPhoto, globalSettings.watermark]
  );

  const handleApplyPreset = useCallback(
    (presetId: string) => {
      const preset = GENRE_PRESETS.find((p) => p.id === presetId);
      if (!preset) return;
      handleUpdateSettings({
        frameEnabled: true,
        uppercaseSpecs: false,
        logoTone: 'brand',
        ...preset.settings,
        presetId: preset.id,
      });
    },
    [handleUpdateSettings]
  );

  const handleClearOverride = useCallback(() => {
    if (!currentPhoto) return;
    setPhotos((prev) =>
      prev.map((p) => (p.id === currentPhoto.id ? { ...p, customSettings: null } : p))
    );
    setIsPerPhotoScope(false);
    showToast('已恢复跟随全局样式');
  }, [currentPhoto, showToast]);

  // One-click Smart Genre Match for ALL photos individually! (Solves Pain Point 3 at batch scale)
  const handleSmartMatchAll = useCallback(() => {
    if (photos.length === 0) return;
    setPhotos((prev) =>
      prev.map((photo) => {
        const preset = GENRE_PRESETS.find(
          (g) => g.id === photo.toneProfile.recommendedPresetId
        );
        if (!preset) return photo;
        return {
          ...photo,
          customSettings: {
            ...(photo.customSettings || {}),
            ...preset.settings,
            presetId: preset.id,
          },
        };
      })
    );
    setIsPerPhotoScope(true);
    showToast(`已为全部 ${photos.length} 张照片分别匹配最适合题材的边框风格`);
  }, [photos.length, showToast]);

  const handleUpdateExif = useCallback(
    (patch: Partial<ExifData>) => {
      if (!currentPhoto) return;
      setPhotos((prev) =>
        prev.map((p) => {
          if (p.id !== currentPhoto.id) return p;
          const nextExif = { ...p.exif, ...patch };
          const nextLogo = detectBrandLogo(nextExif.make, nextExif.model, nextExif.lens);
          return {
            ...p,
            exif: nextExif,
            detectedLogoId: nextLogo !== 'none' ? nextLogo : p.detectedLogoId,
          };
        })
      );
    },
    [currentPhoto]
  );

  const handleRemovePhoto = useCallback(
    (id: string) => {
      setPhotos((prev) => {
        const target = prev.find((p) => p.id === id);
        if (target && !target.isDemo) {
          URL.revokeObjectURL(target.objectUrl);
        }
        const next = prev.filter((p) => p.id !== id);
        if (selectedId === id) {
          setSelectedId(next[0]?.id ?? null);
        }
        return next;
      });
    },
    [selectedId]
  );

  // Export execution
  const handleConfirmExport = async () => {
    if (!currentPhoto) return;
    setIsExporting(true);
    try {
      if (exportMode === 'single') {
        setExportProgress(`正在全分辨率渲染 ${currentPhoto.name}...`);
        await exportSinglePhoto(currentPhoto, globalSettings, exportOptions);
        showToast('已保存当前照片');
      } else {
        await exportBatchZip(photos, globalSettings, exportOptions, (done, total, name) => {
          setExportProgress(`处理进度 ${done}/${total} · ${name}`);
        });
        showToast(`批量导出完成（共 ${photos.length} 张）`);
      }
      setExportModalOpen(false);
    } catch (err) {
      showToast(`导出失败：${err instanceof Error ? err.message : '未知错误'}`);
    } finally {
      setIsExporting(false);
      setExportProgress('');
    }
  };

  // Drag-and-drop handlers
  const onDragOver = (e: React.DragEvent) => {
    e.preventDefault();
    setIsDragging(true);
  };
  const onDragLeave = (e: React.DragEvent) => {
    if (e.currentTarget === e.target) setIsDragging(false);
  };
  const onDrop = (e: React.DragEvent) => {
    e.preventDefault();
    setIsDragging(false);
    if (e.dataTransfer.files?.length) {
      importFiles(e.dataTransfer.files);
    }
  };

  return (
    <div
      className="h-screen w-screen flex flex-col bg-[#0d0e11] text-zinc-100 overflow-hidden relative"
      onDragOver={onDragOver}
      onDragLeave={onDragLeave}
      onDrop={onDrop}
    >
      {/* Hidden multi-file picker */}
      <input
        ref={fileInputRef}
        type="file"
        multiple
        accept="image/*"
        onChange={(e) => {
          if (e.target.files?.length) importFiles(e.target.files);
          e.target.value = '';
        }}
        className="hidden"
      />

      {/* ================= TOP STUDIO BAR ================= */}
      <header className="h-[54px] shrink-0 px-4 border-b border-white/8 bg-[#121418] flex items-center justify-between gap-3 z-20">
        <div className="flex items-center gap-3">
          <div className="w-8 h-8 rounded-xl bg-gradient-to-br from-amber-300 to-amber-500 text-zinc-950 flex items-center justify-center shadow-lg shadow-amber-500/20">
            <Aperture className="w-4.5 h-4.5 stroke-[2.2]" />
          </div>
          <div>
            <div className="flex items-center gap-2">
              <h1 className="text-sm font-semibold tracking-tight text-white whitespace-nowrap">FrameCraft</h1>
              <span className="hidden 2xl:inline-flex text-[10px] px-1.5 py-0.5 rounded bg-white/8 text-zinc-400 font-medium whitespace-nowrap">
                Nikon · vivo ZEISS
              </span>
            </div>
            <p className="hidden xl:block text-[10px] text-zinc-500 -mt-0.5 whitespace-nowrap">
              摄影边框 & 艺术水印双工作室
            </p>
          </div>

          {/* TWO MAJOR TOP-LEVEL WORKSPACES: 艺术边框 & 艺术水印 */}
          <div className="ml-2 flex items-center p-1 rounded-xl bg-[#0b0c0f] border border-white/10">
            <button
              onClick={() => setStudioMode('frame')}
              className={`px-3 py-1.5 rounded-lg text-xs font-semibold transition flex items-center gap-1.5 whitespace-nowrap ${
                studioMode === 'frame'
                  ? 'bg-amber-400 text-zinc-950 shadow-sm'
                  : 'text-zinc-400 hover:text-zinc-100'
              }`}
            >
              <Frame className="w-3.5 h-3.5" />
              <span>艺术边框</span>
              <span
                className={`w-1.5 h-1.5 rounded-full ${
                  effectiveSettings.frameEnabled
                    ? studioMode === 'frame'
                      ? 'bg-zinc-950/70'
                      : 'bg-emerald-400'
                    : 'bg-zinc-600'
                }`}
              />
            </button>
            <button
              onClick={() => setStudioMode('watermark')}
              className={`px-3 py-1.5 rounded-lg text-xs font-semibold transition flex items-center gap-1.5 whitespace-nowrap ${
                studioMode === 'watermark'
                  ? 'bg-amber-400 text-zinc-950 shadow-sm'
                  : 'text-zinc-400 hover:text-zinc-100'
              }`}
            >
              <Stamp className="w-3.5 h-3.5" />
              <span>艺术水印</span>
              <span
                className={`w-1.5 h-1.5 rounded-full ${
                  effectiveSettings.watermark.enabled
                    ? studioMode === 'watermark'
                      ? 'bg-zinc-950/70'
                      : 'bg-amber-400'
                    : 'bg-zinc-600'
                }`}
              />
            </button>
          </div>
        </div>

        <div className="flex items-center gap-2">
          <button
            onClick={() => fileInputRef.current?.click()}
            className="px-3 py-1.5 rounded-lg text-xs font-medium bg-white/[0.06] hover:bg-white/[0.11] text-zinc-100 border border-white/10 transition flex items-center gap-1.5"
          >
            <FolderPlus className="w-3.5 h-3.5 text-amber-300" />
            导入照片
          </button>

          <button
            onClick={handleSmartMatchAll}
            disabled={photos.length === 0}
            title="根据每张照片的影调与比例，分别为每张图匹配最契合的题材边框"
            className="px-3 py-1.5 rounded-lg text-xs font-medium bg-amber-400/12 hover:bg-amber-400/20 text-amber-200 border border-amber-400/30 transition flex items-center gap-1.5 disabled:opacity-40"
          >
            <Wand2 className="w-3.5 h-3.5" />
            全部智能适配题材
          </button>

          <button
            onMouseDown={() => setShowOriginal(true)}
            onMouseUp={() => setShowOriginal(false)}
            onMouseLeave={() => setShowOriginal(false)}
            disabled={!currentPhoto}
            title="按住鼠标或按住 Space 键查看原图对比"
            className={`px-2.5 py-1.5 rounded-lg text-xs border transition flex items-center gap-1.5 ${
              showOriginal
                ? 'bg-white text-zinc-950 border-white font-medium'
                : 'bg-white/[0.03] border-white/8 text-zinc-300 hover:bg-white/[0.08]'
            }`}
          >
            <Eye className="w-3.5 h-3.5" />
            对比原图
          </button>

          <div className="w-px h-5 bg-white/10 mx-1" />

          <button
            onClick={() => {
              setExportMode('single');
              setExportModalOpen(true);
            }}
            disabled={!currentPhoto}
            className="px-3 py-1.5 rounded-lg text-xs font-medium bg-white/[0.06] hover:bg-white/[0.12] text-zinc-100 border border-white/10 transition flex items-center gap-1.5 disabled:opacity-40"
          >
            <Download className="w-3.5 h-3.5" />
            导出当前
          </button>

          <button
            onClick={() => {
              setExportMode('batch');
              setExportModalOpen(true);
            }}
            disabled={photos.length === 0}
            className="px-3.5 py-1.5 rounded-lg text-xs font-semibold bg-amber-400 hover:bg-amber-300 text-zinc-950 transition flex items-center gap-1.5 shadow-sm shadow-amber-500/20 disabled:opacity-40"
          >
            <Layers className="w-3.5 h-3.5" />
            批量导出 ({photos.length})
          </button>
        </div>
      </header>

      {/* ================= MAIN WORKSPACE ================= */}
      <div className="flex-1 flex min-h-0">
        {/* LEFT FILMSTRIP SIDEBAR */}
        <aside className="w-[176px] xl:w-[218px] shrink-0 h-full border-r border-white/8 bg-[#111317] flex flex-col">
          <div className="p-3 border-b border-white/8">
            <button
              onClick={() => fileInputRef.current?.click()}
              className="w-full py-3 px-3 rounded-xl border border-dashed border-white/16 hover:border-amber-400/60 bg-white/[0.02] hover:bg-amber-400/[0.04] transition flex flex-col items-center gap-1 text-center"
            >
              <ImageIcon className="w-4 h-4 text-zinc-400" />
              <span className="text-[11px] font-medium text-zinc-200">拖入或点击选图</span>
              <span className="text-[10px] text-zinc-500">
                自动读取 EXIF · 本地无损处理
              </span>
            </button>
          </div>

          <div className="px-3 pt-2.5 pb-1.5 flex items-center justify-between text-[10px] text-zinc-500">
            <span>照片队列 ({photos.length})</span>
            {photos.some((p) => p.isDemo) && (
              <span className="text-amber-400/80">内置示例</span>
            )}
          </div>

          <div className="flex-1 overflow-y-auto px-2.5 pb-3 space-y-2">
            {photos.map((item) => {
              const active = item.id === currentPhoto?.id;
              const ratioStr = formatRatioApprox(item.aspectRatio);
              return (
                <div
                  key={item.id}
                  onClick={() => setSelectedId(item.id)}
                  className={`group relative rounded-xl p-1.5 border cursor-pointer transition ${
                    active
                      ? 'border-amber-400/80 bg-amber-400/10'
                      : 'border-white/6 bg-white/[0.02] hover:border-white/18'
                  }`}
                >
                  <div className="relative h-24 w-full rounded-lg overflow-hidden bg-black/50 flex items-center justify-center">
                    <img
                      src={item.objectUrl}
                      alt={item.name}
                      className="max-h-full max-w-full object-contain"
                    />
                    <span className="absolute bottom-1 left-1 px-1.5 py-0.5 rounded bg-black/75 text-[9px] font-mono text-zinc-200 backdrop-blur-sm">
                      {ratioStr}
                    </span>
                    {item.customSettings && (
                      <span
                        title="此照片使用了独立样式"
                        className="absolute top-1 left-1 px-1.5 py-0.5 rounded bg-amber-400/90 text-[9px] font-semibold text-zinc-950"
                      >
                        独立
                      </span>
                    )}
                    <button
                      onClick={(e) => {
                        e.stopPropagation();
                        handleRemovePhoto(item.id);
                      }}
                      title="移除"
                      className="absolute top-1 right-1 p-1 rounded-md bg-black/70 text-zinc-300 hover:text-red-400 opacity-0 group-hover:opacity-100 transition"
                    >
                      <Trash2 className="w-3 h-3" />
                    </button>
                  </div>

                  <div className="mt-1.5 px-0.5">
                    <div className="text-[11px] font-medium text-zinc-200 truncate">
                      {item.exif.model || item.name}
                    </div>
                    <div className="flex items-center justify-between text-[10px] text-zinc-500 mt-0.5">
                      <span className="truncate">{item.toneProfile.moodTag}</span>
                    </div>
                  </div>
                </div>
              );
            })}
          </div>
        </aside>

        {/* CENTER DARKROOM LIGHTBOX STAGE */}
        <main className="flex-1 min-w-0 h-full flex flex-col bg-[#0c0d10] relative">
          {/* Top floating intelligence HUD */}
          {currentPhoto && (
            <div className="px-5 py-2.5 border-b border-white/6 bg-[#101115]/90 flex items-center justify-between gap-3 text-[11px] flex-wrap">
              <div className="flex items-center gap-2 flex-wrap">
                <span className="px-2 py-0.5 rounded-md bg-white/[0.06] border border-white/8 text-zinc-200 font-medium">
                  {describeAspectBucket(
                    currentPhoto.aspectBucket,
                    currentPhoto.width,
                    currentPhoto.height
                  )}
                </span>

                {renderMeta.adaptationNote && effectiveSettings.autoAdaptAspect && (
                  <span className="px-2 py-0.5 rounded-md bg-emerald-500/10 border border-emerald-400/25 text-emerald-300 text-[10px]">
                    {renderMeta.adaptationNote}
                  </span>
                )}

                {effectiveSettings.presetId !==
                  currentPhoto.toneProfile.recommendedPresetId && (
                  <button
                    onClick={() =>
                      handleApplyPreset(currentPhoto.toneProfile.recommendedPresetId)
                    }
                    className="px-2 py-0.5 rounded-md bg-amber-400/12 border border-amber-400/30 text-amber-200 hover:bg-amber-400/20 transition flex items-center gap-1 text-[10px]"
                  >
                    <Sparkles className="w-3 h-3" />
                    题材建议：应用「
                    {GENRE_PRESETS.find(
                      (p) => p.id === currentPhoto.toneProfile.recommendedPresetId
                    )?.name ?? '推荐风格'}
                    」
                  </button>
                )}
              </div>

              <div className="flex items-center gap-2 font-mono text-[10px] text-zinc-400">
                <span>
                  原片 {currentPhoto.width}×{currentPhoto.height}
                </span>
                {renderMeta.canvasWidth > 0 && (
                  <>
                    <span>→</span>
                    <span className="text-zinc-200">
                      成品 {renderMeta.canvasWidth}×{renderMeta.canvasHeight} (
                      {formatRatioApprox(
                        renderMeta.canvasWidth / Math.max(1, renderMeta.canvasHeight)
                      )}
                      )
                    </span>
                  </>
                )}
              </div>
            </div>
          )}

          {/* Canvas Preview Area */}
          <div
            className="flex-1 min-h-0 flex items-center justify-center p-7 overflow-hidden relative"
            style={{
              backgroundImage:
                'radial-gradient(circle at 50% 45%, rgba(255,255,255,0.03) 0%, rgba(0,0,0,0) 70%)',
            }}
          >
            {currentPhoto ? (
              <div className="relative max-w-full max-h-full flex items-center justify-center">
                <canvas
                  ref={canvasRef}
                  className={`max-w-full max-h-[calc(100vh-160px)] w-auto h-auto object-contain shadow-[0_24px_70px_rgba(0,0,0,0.72)] ring-1 ring-white/10 transition-opacity duration-150 ${
                    showOriginal ? 'opacity-0 pointer-events-none' : 'opacity-100'
                  }`}
                />
                {showOriginal && (
                  <img
                    src={currentPhoto.objectUrl}
                    alt="Original"
                    className="absolute inset-0 m-auto max-w-full max-h-[calc(100vh-160px)] w-auto h-auto object-contain shadow-[0_24px_70px_rgba(0,0,0,0.72)] ring-1 ring-white/15"
                  />
                )}
                {showOriginal && (
                  <div className="absolute top-3 left-1/2 -translate-x-1/2 px-3 py-1 rounded-full bg-black/80 text-white text-[11px] font-medium border border-white/15 backdrop-blur">
                    原图预览（松开返回成品）
                  </div>
                )}
              </div>
            ) : (
              <div className="text-center space-y-3">
                <div className="w-14 h-14 mx-auto rounded-2xl bg-white/[0.04] border border-white/10 flex items-center justify-center">
                  <ImageIcon className="w-6 h-6 text-zinc-500" />
                </div>
                <p className="text-sm text-zinc-300">拖入照片开始创作边框</p>
                <button
                  onClick={() => fileInputRef.current?.click()}
                  className="px-4 py-2 rounded-lg bg-amber-400 text-zinc-950 text-xs font-semibold hover:bg-amber-300 transition"
                >
                  选择本地照片
                </button>
              </div>
            )}
          </div>
        </main>

        {/* RIGHT WORKSPACE PANEL: Switched cleanly between Border Studio & Watermark Studio */}
        {studioMode === 'frame' ? (
          <InspectorPanel
            photo={currentPhoto}
            settings={effectiveSettings}
            isPerPhotoScope={isPerPhotoScope}
            hasCustomOverride={Boolean(currentPhoto?.customSettings)}
            adaptationNote={renderMeta.adaptationNote}
            onToggleScope={setIsPerPhotoScope}
            onClearOverride={handleClearOverride}
            onUpdateSettings={handleUpdateSettings}
            onUpdateFields={handleUpdateFields}
            onApplyPreset={handleApplyPreset}
            onUpdateExif={handleUpdateExif}
          />
        ) : (
          <WatermarkStudioPanel
            photo={currentPhoto}
            settings={effectiveSettings}
            isPerPhotoScope={isPerPhotoScope}
            hasCustomOverride={Boolean(currentPhoto?.customSettings)}
            onToggleScope={setIsPerPhotoScope}
            onClearOverride={handleClearOverride}
            onUpdateSettings={handleUpdateSettings}
            onUpdateWatermark={handleUpdateWatermark}
            onSwitchToFrame={() => setStudioMode('frame')}
          />
        )}
      </div>

      {/* Drag & Drop full-screen overlay */}
      {isDragging && (
        <div className="fixed inset-0 z-50 bg-black/75 backdrop-blur-sm flex items-center justify-center pointer-events-none">
          <div className="px-10 py-8 rounded-2xl border-2 border-dashed border-amber-400 bg-[#15171c]/95 text-center space-y-2">
            <FolderPlus className="w-10 h-10 text-amber-400 mx-auto" />
            <div className="text-base font-semibold text-white">松开鼠标导入照片</div>
            <div className="text-xs text-zinc-400">
              支持批量导入 · 自动解析 Nikon / vivo EXIF 与影调题材
            </div>
          </div>
        </div>
      )}

      {/* Export Dialog */}
      <ExportModal
        open={exportModalOpen}
        mode={exportMode}
        photoCount={photos.length}
        currentPhotoName={currentPhoto?.name ?? ''}
        options={exportOptions}
        isExporting={isExporting}
        progressText={exportProgress}
        onChange={setExportOptions}
        onConfirm={handleConfirmExport}
        onClose={() => setExportModalOpen(false)}
      />

      {/* Toast Notification */}
      {toastMsg && (
        <div className="fixed bottom-5 left-1/2 -translate-x-1/2 z-50 px-4 py-2 rounded-full bg-zinc-900/95 border border-white/15 text-xs text-zinc-100 shadow-2xl backdrop-blur">
          {toastMsg}
        </div>
      )}
    </div>
  );
}
