import React from 'react';
import { Download, Layers, X } from 'lucide-react';
import type { ExportOptions } from '../types/frame';

interface ExportModalProps {
  open: boolean;
  mode: 'single' | 'batch';
  photoCount: number;
  currentPhotoName: string;
  options: ExportOptions;
  isExporting: boolean;
  progressText: string;
  onChange: (next: ExportOptions) => void;
  onConfirm: () => void;
  onClose: () => void;
}

export const ExportModal: React.FC<ExportModalProps> = ({
  open,
  mode,
  photoCount,
  currentPhotoName,
  options,
  isExporting,
  progressText,
  onChange,
  onConfirm,
  onClose,
}) => {
  if (!open) return null;

  return (
    <div className="fixed inset-0 z-50 flex items-center justify-center bg-black/70 backdrop-blur-sm p-4">
      <div className="w-full max-w-md rounded-2xl border border-white/10 bg-[#17191e] shadow-2xl overflow-hidden">
        <div className="flex items-center justify-between px-5 py-4 border-b border-white/8">
          <div className="flex items-center gap-2.5">
            {mode === 'batch' ? (
              <Layers className="w-4 h-4 text-amber-400" />
            ) : (
              <Download className="w-4 h-4 text-amber-400" />
            )}
            <h3 className="text-sm font-semibold text-white">
              {mode === 'batch' ? `批量导出 ZIP (${photoCount} 张)` : '导出当前照片'}
            </h3>
          </div>
          <button
            onClick={onClose}
            disabled={isExporting}
            className="p-1 rounded-lg text-zinc-400 hover:text-white hover:bg-white/10 transition"
          >
            <X className="w-4 h-4" />
          </button>
        </div>

        <div className="p-5 space-y-4 text-xs">
          {mode === 'single' && (
            <div className="px-3 py-2 rounded-lg bg-white/[0.03] border border-white/6 text-zinc-400 truncate">
              源文件：<span className="text-zinc-200">{currentPhotoName}</span>
            </div>
          )}

          {/* Format */}
          <div>
            <label className="block text-zinc-400 mb-1.5 font-medium">输出格式</label>
            <div className="grid grid-cols-3 gap-2">
              {(
                [
                  ['image/jpeg', 'JPEG', '画质体积均衡'],
                  ['image/png', 'PNG', '无损最高画质'],
                  ['image/webp', 'WebP', '轻量分享'],
                ] as const
              ).map(([fmt, title, sub]) => (
                <button
                  key={fmt}
                  onClick={() => onChange({ ...options, format: fmt })}
                  className={`p-2.5 rounded-xl border text-left transition ${
                    options.format === fmt
                      ? 'border-amber-400/70 bg-amber-400/10 text-white'
                      : 'border-white/8 bg-white/[0.02] text-zinc-400 hover:border-white/20'
                  }`}
                >
                  <div className="font-semibold text-xs">{title}</div>
                  <div className="text-[10px] opacity-70 mt-0.5">{sub}</div>
                </button>
              ))}
            </div>
          </div>

          {/* Quality */}
          {options.format !== 'image/png' && (
            <div>
              <div className="flex justify-between text-zinc-400 mb-1.5">
                <span className="font-medium">导出画质</span>
                <span className="font-mono text-zinc-200">{Math.round(options.quality * 100)}%</span>
              </div>
              <input
                type="range"
                min={0.75}
                max={1.0}
                step={0.01}
                value={options.quality}
                onChange={(e) => onChange({ ...options, quality: parseFloat(e.target.value) })}
                className="w-full studio-slider"
              />
            </div>
          )}

          {/* Resolution */}
          <div>
            <label className="block text-zinc-400 mb-1.5 font-medium">输出分辨率</label>
            <div className="grid grid-cols-3 gap-2">
              {(
                [
                  [0, '原图无损', '保持原始像素'],
                  [4096, '4K 精选', '长边 ≤ 4096px'],
                  [2400, '社交直出', '长边 ≤ 2400px'],
                ] as const
              ).map(([val, label, sub]) => (
                <button
                  key={val}
                  onClick={() => onChange({ ...options, maxLongEdge: val })}
                  className={`p-2 rounded-xl border text-left transition ${
                    options.maxLongEdge === val
                      ? 'border-amber-400/70 bg-amber-400/10 text-white'
                      : 'border-white/8 bg-white/[0.02] text-zinc-400 hover:border-white/20'
                  }`}
                >
                  <div className="font-medium">{label}</div>
                  <div className="text-[10px] opacity-70 mt-0.5">{sub}</div>
                </button>
              ))}
            </div>
          </div>

          {/* Suffix */}
          <div>
            <label className="block text-zinc-400 mb-1.5 font-medium">文件名后缀</label>
            <input
              type="text"
              value={options.filenameSuffix}
              onChange={(e) => onChange({ ...options, filenameSuffix: e.target.value })}
              className="w-full px-3 py-2 rounded-lg bg-[#0f1014] border border-white/10 text-zinc-100 focus:border-amber-400/60 outline-none font-mono"
              placeholder="_framed"
            />
          </div>

          {isExporting && (
            <div className="px-3 py-2.5 rounded-lg bg-amber-500/10 border border-amber-500/25 text-amber-200 flex items-center gap-2">
              <div className="w-3.5 h-3.5 border-2 border-amber-400 border-t-transparent rounded-full animate-spin shrink-0" />
              <span className="truncate">{progressText || '正在全分辨率渲染...'}</span>
            </div>
          )}
        </div>

        <div className="flex items-center justify-end gap-2 px-5 py-3.5 border-t border-white/8 bg-[#13151a]">
          <button
            onClick={onClose}
            disabled={isExporting}
            className="px-3.5 py-2 rounded-lg text-xs text-zinc-300 hover:bg-white/8 transition"
          >
            取消
          </button>
          <button
            onClick={onConfirm}
            disabled={isExporting}
            className="px-4 py-2 rounded-lg text-xs font-semibold bg-amber-400 text-zinc-950 hover:bg-amber-300 disabled:opacity-50 transition flex items-center gap-1.5"
          >
            <Download className="w-3.5 h-3.5" />
            {isExporting ? '导出中...' : mode === 'batch' ? '开始批量导出' : '立即保存'}
          </button>
        </div>
      </div>
    </div>
  );
};
