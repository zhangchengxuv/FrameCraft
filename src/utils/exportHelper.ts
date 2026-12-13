import JSZip from 'jszip';
import type { ExportOptions, FrameSettings, PhotoItem } from '../types/frame';
import { renderFramedPhoto } from './canvasRenderer';

function getExtension(format: ExportOptions['format']): string {
  if (format === 'image/png') return 'png';
  if (format === 'image/webp') return 'webp';
  return 'jpg';
}

function stripExtension(name: string): string {
  const idx = name.lastIndexOf('.');
  return idx > 0 ? name.slice(0, idx) : name;
}

export function resolvePhotoSettings(
  globalSettings: FrameSettings,
  photo: PhotoItem
): FrameSettings {
  if (!photo.customSettings) return globalSettings;
  return {
    ...globalSettings,
    ...photo.customSettings,
    fields: {
      ...globalSettings.fields,
      ...(photo.customSettings.fields || {}),
    },
    watermark: {
      ...globalSettings.watermark,
      ...(photo.customSettings.watermark || {}),
    },
  };
}

export async function renderPhotoToBlob(
  photo: PhotoItem,
  settings: FrameSettings,
  options: ExportOptions
): Promise<Blob> {
  const offscreen = document.createElement('canvas');
  await renderFramedPhoto(offscreen, photo, settings, options.maxLongEdge);

  return new Promise<Blob>((resolve, reject) => {
    offscreen.toBlob(
      (blob) => {
        if (blob) resolve(blob);
        else reject(new Error('Canvas 导出失败'));
      },
      options.format,
      options.format === 'image/png' ? undefined : options.quality
    );
  });
}

function triggerDownload(blob: Blob, filename: string) {
  const url = URL.createObjectURL(blob);
  const a = document.createElement('a');
  a.href = url;
  a.download = filename;
  document.body.appendChild(a);
  a.click();
  document.body.removeChild(a);
  setTimeout(() => URL.revokeObjectURL(url), 1500);
}

export async function exportSinglePhoto(
  photo: PhotoItem,
  globalSettings: FrameSettings,
  options: ExportOptions
): Promise<void> {
  const merged = resolvePhotoSettings(globalSettings, photo);
  const blob = await renderPhotoToBlob(photo, merged, options);
  const ext = getExtension(options.format);
  const filename = `${stripExtension(photo.name)}${options.filenameSuffix}.${ext}`;
  triggerDownload(blob, filename);
}

export async function exportBatchZip(
  photos: PhotoItem[],
  globalSettings: FrameSettings,
  options: ExportOptions,
  onProgress?: (done: number, total: number, currentName: string) => void
): Promise<void> {
  const zip = new JSZip();
  const ext = getExtension(options.format);
  const usedNames = new Set<string>();

  for (let i = 0; i < photos.length; i++) {
    const photo = photos[i];
    onProgress?.(i, photos.length, photo.name);
    const merged = resolvePhotoSettings(globalSettings, photo);
    const blob = await renderPhotoToBlob(photo, merged, options);

    let base = `${stripExtension(photo.name)}${options.filenameSuffix}`;
    let finalName = `${base}.${ext}`;
    let dup = 2;
    while (usedNames.has(finalName)) {
      finalName = `${base}_${dup}.${ext}`;
      dup++;
    }
    usedNames.add(finalName);
    zip.file(finalName, blob);
  }

  onProgress?.(photos.length, photos.length, '正在打包 ZIP...');
  const zipBlob = await zip.generateAsync({ type: 'blob' });
  const stamp = new Date().toISOString().slice(0, 10).replace(/-/g, '');
  triggerDownload(zipBlob, `FrameCraft_Export_${stamp}_${photos.length}p.zip`);
}
