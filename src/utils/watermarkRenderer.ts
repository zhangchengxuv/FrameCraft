import { loadLogoImage } from '../data/logos';
import type {
  FrameSettings,
  PhotoItem,
  WatermarkPosition,
  WatermarkSettings,
} from '../types/frame';
import type { ComputedLayout } from './layoutEngine';

const customWmCache = new Map<string, Promise<HTMLImageElement>>();

function loadCustomWatermarkImage(dataUrl: string): Promise<HTMLImageElement> {
  let p = customWmCache.get(dataUrl);
  if (!p) {
    p = new Promise((resolve, reject) => {
      const img = new Image();
      img.onload = () => resolve(img);
      img.onerror = reject;
      img.src = dataUrl;
    });
    customWmCache.set(dataUrl, p);
  }
  return p;
}

function hasCJK(text: string): boolean {
  return /[\u3040-\u30ff\u3400-\u9fff\uf900-\ufaff]/.test(text);
}

function sampleLocalLuminance(img: HTMLImageElement, position: WatermarkPosition): number {
  const sampleSize = 48;
  const c = document.createElement('canvas');
  c.width = sampleSize;
  c.height = sampleSize;
  const ctx = c.getContext('2d', { willReadFrequently: true });
  if (!ctx) return 100;

  ctx.drawImage(img, 0, 0, sampleSize, sampleSize);

  let x0 = Math.floor(sampleSize * 0.65);
  let y0 = Math.floor(sampleSize * 0.72);
  let w = Math.floor(sampleSize * 0.32);
  let h = Math.floor(sampleSize * 0.25);

  switch (position) {
    case 'top-left':
      x0 = 2;
      y0 = 2;
      break;
    case 'top-right':
      x0 = Math.floor(sampleSize * 0.66);
      y0 = 2;
      break;
    case 'bottom-left':
      x0 = 2;
      y0 = Math.floor(sampleSize * 0.72);
      break;
    case 'bottom-center':
      x0 = Math.floor(sampleSize * 0.34);
      y0 = Math.floor(sampleSize * 0.74);
      break;
    case 'center':
    case 'tiled':
      x0 = Math.floor(sampleSize * 0.25);
      y0 = Math.floor(sampleSize * 0.25);
      w = Math.floor(sampleSize * 0.5);
      h = Math.floor(sampleSize * 0.5);
      break;
    case 'bottom-right':
    default:
      break;
  }

  const data = ctx.getImageData(x0, y0, Math.max(1, w), Math.max(1, h)).data;
  let sum = 0;
  const pixels = data.length / 4;
  for (let i = 0; i < data.length; i += 4) {
    sum += 0.2126 * data[i] + 0.7152 * data[i + 1] + 0.0722 * data[i + 2];
  }
  return sum / Math.max(1, pixels);
}

function resolveWatermarkColor(
  wm: WatermarkSettings,
  localLum: number
): { primary: string; secondary: string; isLightInk: boolean } {
  if (wm.colorMode === 'white') {
    return { primary: '#FAF9F6', secondary: 'rgba(250,249,246,0.75)', isLightInk: true };
  }
  if (wm.colorMode === 'black') {
    return { primary: '#181A1F', secondary: 'rgba(24,26,31,0.68)', isLightInk: false };
  }
  if (wm.colorMode === 'gold') {
    return { primary: '#DFC080', secondary: 'rgba(223,192,128,0.8)', isLightInk: true };
  }
  if (wm.colorMode === 'cinnabar') {
    return { primary: '#BA322A', secondary: 'rgba(186,50,42,0.84)', isLightInk: false };
  }
  if (wm.colorMode === 'custom') {
    return { primary: wm.customColor, secondary: wm.customColor, isLightInk: true };
  }

  // Style-native iconic colors when in auto mode
  if (wm.style === 'cinnabar-seal') {
    return { primary: '#BA322A', secondary: '#FAF5EC', isLightInk: false };
  }
  if (wm.style === 'film-date-stamp') {
    return { primary: '#FF5B2C', secondary: '#FF8657', isLightInk: true };
  }
  if (wm.style === 'live-capsule') {
    return { primary: '#F8FAFC', secondary: 'rgba(248,250,252,0.78)', isLightInk: true };
  }

  const useLight = localLum < 138;
  return useLight
    ? { primary: '#FAF9F6', secondary: 'rgba(250,249,246,0.76)', isLightInk: true }
    : { primary: '#181A1F', secondary: 'rgba(24,26,31,0.68)', isLightInk: false };
}

function formatFilmDate(photo: PhotoItem, fallbackText: string): string {
  const d = photo.exif.rawDate;
  if (d && !Number.isNaN(d.getTime())) {
    const yy = String(d.getFullYear()).slice(-2);
    const mm = String(d.getMonth() + 1).padStart(2, '0');
    const dd = String(d.getDate()).padStart(2, '0');
    return `'${yy}  ${mm}  ${dd}`;
  }
  if (photo.exif.dateTaken) {
    const m = photo.exif.dateTaken.match(/(\d{4})[.\-/](\d{1,2})[.\-/](\d{1,2})/);
    if (m) {
      return `'${m[1].slice(-2)}  ${m[2].padStart(2, '0')}  ${m[3].padStart(2, '0')}`;
    }
  }
  return fallbackText || `'26  12  13`;
}

function buildCompactSpecs(photo: PhotoItem, prefer35mm: boolean): string {
  const fl = prefer35mm
    ? photo.exif.focalLength35mm || photo.exif.focalLength
    : photo.exif.focalLength || photo.exif.focalLength35mm;
  return [fl, photo.exif.aperture, photo.exif.shutterSpeed, photo.exif.iso]
    .filter(Boolean)
    .join(' · ');
}

function measureTracked(ctx: CanvasRenderingContext2D, text: string, track: number): number {
  if (!text) return 0;
  const arr = Array.from(text);
  let w = 0;
  for (let i = 0; i < arr.length; i++) {
    w += ctx.measureText(arr[i]).width + (i < arr.length - 1 ? track : 0);
  }
  return w;
}

function drawTracked(
  ctx: CanvasRenderingContext2D,
  text: string,
  x: number,
  y: number,
  track: number,
  align: 'left' | 'center' | 'right' = 'left'
) {
  if (!text) return;
  const total = measureTracked(ctx, text, track);
  let cx = x;
  if (align === 'center') cx = x - total / 2;
  else if (align === 'right') cx = x - total;
  ctx.textAlign = 'left';
  for (const ch of Array.from(text)) {
    ctx.fillText(ch, cx, y);
    cx += ctx.measureText(ch).width + track;
  }
}

function drawArcText(
  ctx: CanvasRenderingContext2D,
  text: string,
  radius: number,
  startAngle: number,
  endAngle: number,
  bottomArc = false
) {
  const chars = Array.from(text);
  if (chars.length === 0) return;
  const totalSpan = endAngle - startAngle;
  const step = chars.length > 1 ? totalSpan / (chars.length - 1) : 0;

  for (let i = 0; i < chars.length; i++) {
    const angle = bottomArc ? endAngle - i * step : startAngle + i * step;
    ctx.save();
    ctx.rotate(angle);
    ctx.translate(0, bottomArc ? radius : -radius);
    ctx.textAlign = 'center';
    ctx.textBaseline = 'middle';
    ctx.fillText(chars[i], 0, 0);
    ctx.restore();
  }
}

interface DrawAnchor {
  x: number;
  y: number;
  hAlign: 'left' | 'center' | 'right';
  vAlign: 'top' | 'middle' | 'bottom';
}

function getAnchor(L: ComputedLayout, wm: WatermarkSettings): DrawAnchor {
  const shortEdge = Math.min(L.photoWidth, L.photoHeight);
  const padX = Math.round(shortEdge * wm.margin);
  const padY = Math.round(shortEdge * wm.margin);

  switch (wm.position) {
    case 'top-left':
      return { x: L.photoX + padX, y: L.photoY + padY, hAlign: 'left', vAlign: 'top' };
    case 'top-right':
      return { x: L.photoX + L.photoWidth - padX, y: L.photoY + padY, hAlign: 'right', vAlign: 'top' };
    case 'bottom-left':
      return { x: L.photoX + padX, y: L.photoY + L.photoHeight - padY, hAlign: 'left', vAlign: 'bottom' };
    case 'bottom-center':
      return { x: L.photoX + L.photoWidth * 0.5, y: L.photoY + L.photoHeight - padY, hAlign: 'center', vAlign: 'bottom' };
    case 'center':
      return { x: L.photoX + L.photoWidth * 0.5, y: L.photoY + L.photoHeight * 0.5, hAlign: 'center', vAlign: 'middle' };
    case 'bottom-right':
    default:
      return { x: L.photoX + L.photoWidth - padX, y: L.photoY + L.photoHeight - padY, hAlign: 'right', vAlign: 'bottom' };
  }
}

interface BrandLogoAsset {
  img: HTMLImageElement;
  aspectRatio: number;
  visualHeightFactor: number;
}

/**
 * Draws a single watermark instance centered at (0, 0) in local transformed coordinates,
 * returning its bounding box (w, h) so corner/center/tiled anchors position it cleanly.
 */
function measureAndDrawStamp(
  ctx: CanvasRenderingContext2D,
  wm: WatermarkSettings,
  settings: FrameSettings,
  photo: PhotoItem,
  baseSize: number,
  colors: { primary: string; secondary: string; isLightInk: boolean },
  customImg: HTMLImageElement | null,
  brandLogo: BrandLogoAsset | null,
  drawNow: boolean
): { width: number; height: number } {
  const mainText = wm.text.trim() || photo.exif.model || 'FrameCraft';
  const subText = wm.subtext.trim();
  const compactSpecs = buildCompactSpecs(photo, settings.fields.prefer35mmFocal);

  switch (wm.style) {
    // =========================================================================
    // A. SMARTPHONE FLAGSHIP WATERMARKS (小米/vivo/华为/OPPO 旗舰风格)
    // =========================================================================
    case 'shot-on-brand': {
      // Iconic "Shot on vivo X200 Pro mini" + Official Brand Logo + EXIF specs
      const line1 = `SHOT ON ${(photo.exif.model || mainText).toUpperCase()}`;
      const line2 = subText || compactSpecs || photo.exif.lens;
      const f1 = Math.round(baseSize * 0.31);
      const f2 = Math.round(baseSize * 0.21);
      const t1 = f1 * 0.08;
      const t2 = f2 * 0.08;

      ctx.font = `700 ${f1}px 'Inter', 'Noto Sans SC', sans-serif`;
      const w1 = measureTracked(ctx, line1, t1);
      ctx.font = `400 ${f2}px 'Inter', 'Noto Sans SC', sans-serif`;
      const w2 = line2 ? measureTracked(ctx, line2, t2) : 0;
      const textW = Math.max(w1, w2);

      const logoH = brandLogo ? Math.round(baseSize * (brandLogo.aspectRatio > 2 ? 0.42 : 0.62)) : 0;
      const logoW = brandLogo ? Math.round(logoH * brandLogo.aspectRatio) : 0;
      const gap = brandLogo ? Math.round(baseSize * 0.26) : 0;

      const totalW = logoW + gap + textW;
      const totalH = Math.max(logoH, f1 + (line2 ? f2 * 1.55 : f1 * 0.3));

      if (drawNow) {
        ctx.textBaseline = 'middle';
        let cursorX = -totalW / 2;

        if (brandLogo) {
          ctx.drawImage(brandLogo.img, cursorX, -logoH / 2, logoW, logoH);
          cursorX += logoW;
          // Crisp hairline vertical divider
          ctx.fillStyle = colors.secondary;
          const divH = Math.round(totalH * 0.68);
          ctx.fillRect(cursorX + gap * 0.46, -divH / 2, Math.max(1.2, baseSize * 0.02), divH);
          cursorX += gap;
        }

        const row1Y = line2 ? -f2 * 0.68 : 0;
        const row2Y = f1 * 0.62;
        ctx.fillStyle = colors.primary;
        ctx.font = `700 ${f1}px 'Inter', 'Noto Sans SC', sans-serif`;
        drawTracked(ctx, line1, cursorX, row1Y, t1, 'left');

        if (line2) {
          ctx.fillStyle = colors.secondary;
          ctx.font = `400 ${f2}px 'Inter', 'Noto Sans SC', sans-serif`;
          drawTracked(ctx, line2, cursorX, row2Y, t2, 'left');
        }
      }
      return { width: totalW, height: totalH };
    }

    case 'xmage-badge': {
      // Huawei XMAGE / Flagship restrained red-tag hardware corner badge
      const badgeLabel = /nikon/i.test(photo.exif.make)
        ? 'NIKON Z'
        : /vivo/i.test(photo.exif.make)
          ? 'ZEISS T*'
          : 'XMAGE';
      const rightText = photo.exif.model
        ? `${photo.exif.model}${compactSpecs ? `  ·  ${compactSpecs}` : ''}`
        : mainText;

      const bFont = Math.round(baseSize * 0.24);
      const rFont = Math.round(baseSize * 0.24);
      ctx.font = `700 ${bFont}px 'Inter', sans-serif`;
      const bwText = measureTracked(ctx, badgeLabel, bFont * 0.14);
      const pillPadX = Math.round(bFont * 0.55);
      const pillW = bwText + pillPadX * 2;
      const pillH = Math.round(bFont * 1.72);

      ctx.font = `500 ${rFont}px 'Inter', 'Noto Sans SC', sans-serif`;
      const rwText = measureTracked(ctx, rightText, rFont * 0.05);
      const gap = Math.round(baseSize * 0.2);

      const totalW = pillW + gap + rwText;
      const totalH = Math.max(pillH, rFont * 1.6);

      if (drawNow) {
        const startX = -totalW / 2;
        const badgeColor = /nikon/i.test(photo.exif.make)
          ? '#EAB308'
          : /vivo/i.test(photo.exif.make)
            ? '#141E8C'
            : '#C81E2B';
        const badgeFg = /nikon/i.test(photo.exif.make) ? '#111111' : '#FFFFFF';

        ctx.save();
        ctx.beginPath();
        ctx.roundRect(startX, -pillH / 2, pillW, pillH, Math.max(3, pillH * 0.18));
        ctx.fillStyle = wm.colorMode === 'auto' ? badgeColor : colors.primary;
        ctx.fill();

        ctx.textBaseline = 'middle';
        ctx.fillStyle = wm.colorMode === 'auto' ? badgeFg : colors.isLightInk ? '#111214' : '#FFFFFF';
        ctx.font = `700 ${bFont}px 'Inter', sans-serif`;
        drawTracked(ctx, badgeLabel, startX + pillW / 2, 0.5, bFont * 0.14, 'center');

        ctx.fillStyle = colors.primary;
        ctx.font = `500 ${rFont}px 'Inter', 'Noto Sans SC', sans-serif`;
        drawTracked(ctx, rightText, startX + pillW + gap, 0.5, rFont * 0.05, 'left');
        ctx.restore();
      }
      return { width: totalW, height: totalH };
    }

    case 'hasselblad-xpan': {
      // OPPO x Hasselblad / Xiaomi x Leica signature color-bar stacked corner spec
      const topStr = (photo.exif.model || mainText).toUpperCase();
      const botStr = (compactSpecs || subText || photo.exif.dateTaken).toUpperCase();
      const f1 = Math.round(baseSize * 0.3);
      const f2 = Math.round(baseSize * 0.19);
      const t1 = f1 * 0.14;
      const t2 = f2 * 0.12;

      ctx.font = `600 ${f1}px 'Inter', 'Noto Sans SC', sans-serif`;
      const w1 = measureTracked(ctx, topStr, t1);
      ctx.font = `500 ${f2}px 'JetBrains Mono', 'Inter', monospace`;
      const w2 = botStr ? measureTracked(ctx, botStr, t2) : 0;

      const barW = Math.max(3, Math.round(baseSize * 0.065));
      const barGap = Math.round(baseSize * 0.18);
      const totalW = barW + barGap + Math.max(w1, w2);
      const totalH = f1 + (botStr ? f2 * 1.65 : f1 * 0.3);

      if (drawNow) {
        const startX = -totalW / 2;
        const accent = /nikon/i.test(photo.exif.make)
          ? '#FFE100'
          : /vivo/i.test(photo.exif.make)
            ? '#3B82F6'
            : '#F36F21';

        ctx.fillStyle = accent;
        ctx.fillRect(startX, -totalH * 0.44, barW, totalH * 0.88);

        ctx.textBaseline = 'middle';
        ctx.fillStyle = colors.primary;
        ctx.font = `600 ${f1}px 'Inter', 'Noto Sans SC', sans-serif`;
        drawTracked(ctx, topStr, startX + barW + barGap, botStr ? -f2 * 0.65 : 0, t1, 'left');

        if (botStr) {
          ctx.fillStyle = colors.secondary;
          ctx.font = `500 ${f2}px 'JetBrains Mono', 'Inter', monospace`;
          drawTracked(ctx, botStr, startX + barW + barGap, f1 * 0.62, t2, 'left');
        }
      }
      return { width: totalW, height: totalH };
    }

    case 'live-capsule': {
      // Translucent frosted glass rounded EXIF capsule pill (Live Photo / modern flagship style)
      const label = [photo.exif.model || mainText, compactSpecs].filter(Boolean).join('  |  ');
      const fSize = Math.round(baseSize * 0.24);
      ctx.font = `500 ${fSize}px 'Inter', 'Noto Sans SC', sans-serif`;
      const textW = measureTracked(ctx, label, fSize * 0.04);

      const logoH = brandLogo ? Math.round(fSize * (brandLogo.aspectRatio > 2 ? 1.15 : 1.55)) : 0;
      const logoW = brandLogo ? Math.round(logoH * brandLogo.aspectRatio) : 0;
      const gap = brandLogo ? Math.round(fSize * 0.65) : 0;
      const padX = Math.round(fSize * 1.05);
      const pillH = Math.round(Math.max(logoH, fSize) * 1.85);
      const pillW = padX * 2 + logoW + gap + textW;

      if (drawNow) {
        const x = -pillW / 2;
        const y = -pillH / 2;
        ctx.save();
        ctx.beginPath();
        ctx.roundRect(x, y, pillW, pillH, pillH / 2);
        ctx.fillStyle = 'rgba(14, 16, 22, 0.56)';
        ctx.fill();
        ctx.strokeStyle = 'rgba(255, 255, 255, 0.26)';
        ctx.lineWidth = Math.max(1, baseSize * 0.018);
        ctx.stroke();

        let cx = x + padX;
        if (brandLogo) {
          ctx.drawImage(brandLogo.img, cx, -logoH / 2, logoW, logoH);
          cx += logoW + gap;
        }

        ctx.textBaseline = 'middle';
        ctx.fillStyle = '#F8FAFC';
        ctx.font = `500 ${fSize}px 'Inter', 'Noto Sans SC', sans-serif`;
        drawTracked(ctx, label, cx, 0.5, fSize * 0.04, 'left');
        ctx.restore();
      }
      return { width: pillW, height: pillH };
    }

    // =========================================================================
    // B. PHOTO GALLERY & STOCK PLATFORM FORMATS (500px / 图虫 / 视觉中国 / 国家地理 / 马格南)
    // =========================================================================
    case 'gallery-500px': {
      // 500px / Tuchong Photographer Copyright Corner Credit with minimal aperture icon
      const author = mainText.startsWith('©') ? mainText : `© ${mainText}`;
      const platform = subText || '500px  ·  TUCHONG';
      const f1 = Math.round(baseSize * 0.28);
      const f2 = Math.round(baseSize * 0.18);

      ctx.font = `600 ${f1}px 'Inter', 'Noto Sans SC', sans-serif`;
      const w1 = measureTracked(ctx, author, f1 * 0.06);
      ctx.font = `500 ${f2}px 'Inter', 'Noto Sans SC', sans-serif`;
      const w2 = measureTracked(ctx, platform.toUpperCase(), f2 * 0.14);

      const iconD = Math.round(baseSize * 0.46);
      const gap = Math.round(baseSize * 0.18);
      const totalW = iconD + gap + Math.max(w1, w2);
      const totalH = Math.max(iconD, f1 + f2 * 1.55);

      if (drawNow) {
        const startX = -totalW / 2;
        const icx = startX + iconD / 2;
        const r = iconD / 2;

        // Crisp minimalist camera-aperture ring emblem
        ctx.save();
        ctx.strokeStyle = colors.primary;
        ctx.lineWidth = Math.max(1.5, iconD * 0.065);
        ctx.beginPath();
        ctx.arc(icx, 0, r * 0.92, 0, Math.PI * 2);
        ctx.stroke();

        ctx.beginPath();
        ctx.arc(icx, 0, r * 0.34, 0, Math.PI * 2);
        ctx.stroke();

        // 6 subtle aperture blades
        ctx.lineWidth = Math.max(1, iconD * 0.045);
        for (let i = 0; i < 6; i++) {
          const a = (i * Math.PI) / 3;
          ctx.beginPath();
          ctx.moveTo(icx + Math.cos(a) * r * 0.36, Math.sin(a) * r * 0.36);
          ctx.lineTo(icx + Math.cos(a + 0.5) * r * 0.88, Math.sin(a + 0.5) * r * 0.88);
          ctx.stroke();
        }

        ctx.textBaseline = 'middle';
        ctx.fillStyle = colors.primary;
        ctx.font = `600 ${f1}px 'Inter', 'Noto Sans SC', sans-serif`;
        drawTracked(ctx, author, startX + iconD + gap, -f2 * 0.62, f1 * 0.06, 'left');

        ctx.fillStyle = colors.secondary;
        ctx.font = `500 ${f2}px 'Inter', 'Noto Sans SC', sans-serif`;
        drawTracked(ctx, platform.toUpperCase(), startX + iconD + gap, f1 * 0.6, f2 * 0.14, 'left');
        ctx.restore();
      }
      return { width: totalW, height: totalH };
    }

    case 'stock-vcg': {
      // VCG / Getty / Shutterstock commercial stock protection badge with subtle diagonal hairlines
      const title = `© ${mainText.replace(/^©\s*/, '').toUpperCase()}`;
      const idText =
        subText ||
        `VISUAL ARCHIVE  ·  ID ${(photo.exif.dateTaken || '2026.12.13').replace(/\D/g, '') || '20261213'}`;
      const f1 = Math.round(baseSize * 0.34);
      const f2 = Math.round(baseSize * 0.18);

      ctx.font = `700 ${f1}px 'Inter', 'Noto Sans SC', sans-serif`;
      const w1 = measureTracked(ctx, title, f1 * 0.14);
      ctx.font = `500 ${f2}px 'JetBrains Mono', monospace`;
      const w2 = measureTracked(ctx, idText, f2 * 0.1);

      const boxW = Math.max(w1, w2) + baseSize * 0.7;
      const boxH = f1 + f2 * 1.9 + baseSize * 0.35;

      if (drawNow) {
        ctx.save();
        // Subtle protective X-cross hairline behind badge
        ctx.strokeStyle = colors.secondary;
        ctx.lineWidth = Math.max(1, baseSize * 0.015);
        ctx.globalAlpha *= 0.42;
        const arm = Math.max(boxW * 0.68, baseSize * 1.8);
        ctx.beginPath();
        ctx.moveTo(-arm, -arm * 0.42);
        ctx.lineTo(arm, arm * 0.42);
        ctx.moveTo(-arm, arm * 0.42);
        ctx.lineTo(arm, -arm * 0.42);
        ctx.stroke();

        // Crisp hairline copyright frame
        ctx.globalAlpha = wm.opacity;
        ctx.strokeStyle = colors.primary;
        ctx.lineWidth = Math.max(1.2, baseSize * 0.022);
        ctx.strokeRect(-boxW / 2, -boxH / 2, boxW, boxH);

        ctx.textBaseline = 'middle';
        ctx.fillStyle = colors.primary;
        ctx.font = `700 ${f1}px 'Inter', 'Noto Sans SC', sans-serif`;
        drawTracked(ctx, title, 0, -f2 * 0.68, f1 * 0.14, 'center');

        ctx.fillStyle = colors.secondary;
        ctx.font = `500 ${f2}px 'JetBrains Mono', monospace`;
        drawTracked(ctx, idText, 0, f1 * 0.62, f2 * 0.1, 'center');
        ctx.restore();
      }
      return { width: boxW, height: boxH };
    }

    case 'natgeo-badge': {
      // National Geographic iconic golden-yellow vertical rectangle portal + editorial documentary credit
      const portalH = Math.round(baseSize * 0.62);
      const portalW = Math.round(portalH * 0.7);
      const strokeW = Math.max(3, Math.round(portalW * 0.16));

      const line1 = mainText.toUpperCase();
      const line2 = (subText || photo.exif.dateTaken || 'DOCUMENTARY ARCHIVE').toUpperCase();
      const f1 = Math.round(baseSize * 0.27);
      const f2 = Math.round(baseSize * 0.17);

      ctx.font = `700 ${f1}px 'Inter', 'Noto Sans SC', sans-serif`;
      const w1 = measureTracked(ctx, line1, f1 * 0.12);
      ctx.font = `500 ${f2}px 'Inter', 'Noto Sans SC', sans-serif`;
      const w2 = measureTracked(ctx, line2, f2 * 0.14);

      const gap = Math.round(baseSize * 0.22);
      const totalW = portalW + gap + Math.max(w1, w2);
      const totalH = Math.max(portalH, f1 + f2 * 1.6);

      if (drawNow) {
        const startX = -totalW / 2;
        ctx.save();
        ctx.strokeStyle = wm.colorMode === 'auto' ? '#FFCC00' : colors.primary;
        ctx.lineWidth = strokeW;
        ctx.strokeRect(
          startX + strokeW / 2,
          -portalH / 2 + strokeW / 2,
          portalW - strokeW,
          portalH - strokeW
        );

        ctx.textBaseline = 'middle';
        ctx.fillStyle = colors.primary;
        ctx.font = `700 ${f1}px 'Inter', 'Noto Sans SC', sans-serif`;
        drawTracked(ctx, line1, startX + portalW + gap, -f2 * 0.62, f1 * 0.12, 'left');

        ctx.fillStyle = colors.secondary;
        ctx.font = `500 ${f2}px 'Inter', 'Noto Sans SC', sans-serif`;
        drawTracked(ctx, line2, startX + portalW + gap, f1 * 0.62, f2 * 0.14, 'left');
        ctx.restore();
      }
      return { width: totalW, height: totalH };
    }

    case 'magnum-credit': {
      // Magnum Photos press print archival monospace credit line
      const credit = `[ 36A ]  © ${mainText.replace(/^©\s*/, '').toUpperCase()} / ${(subText || photo.exif.dateTaken || 'ARCHIVE 2026').toUpperCase()}`;
      const fSize = Math.round(baseSize * 0.22);
      const track = fSize * 0.14;
      ctx.font = `500 ${fSize}px 'JetBrains Mono', 'Consolas', monospace`;
      const tw = measureTracked(ctx, credit, track);
      const totalH = Math.round(fSize * 1.9);

      if (drawNow) {
        ctx.save();
        ctx.textBaseline = 'middle';
        ctx.fillStyle = colors.primary;
        ctx.font = `500 ${fSize}px 'JetBrains Mono', 'Consolas', monospace`;
        drawTracked(ctx, credit, 0, 0, track, 'center');
        // Subtle fine rule beneath press credit
        ctx.fillStyle = colors.secondary;
        ctx.fillRect(-tw / 2, fSize * 0.78, tw, Math.max(1, fSize * 0.06));
        ctx.restore();
      }
      return { width: tw, height: totalH };
    }

    // =========================================================================
    // C. ARTISTIC & ORIENTAL SIGNATURE WATERMARKS
    // =========================================================================
    case 'calligraphy': {
      const isCjk = hasCJK(mainText);
      const fontSize = Math.round(baseSize * (isCjk ? 0.96 : 1.18));
      const fontFamily = isCjk
        ? `'Ma Shan Zheng', 'STKaiti', 'KaiTi', 'Noto Serif SC', serif`
        : `'Great Vibes', 'Playfair Display', cursive`;

      ctx.font = `400 ${fontSize}px ${fontFamily}`;
      const mainW = ctx.measureText(mainText).width;
      const subSize = Math.round(baseSize * 0.2);
      ctx.font = `500 ${subSize}px 'Inter', 'Noto Sans SC', sans-serif`;
      const subTrackedW = subText ? measureTracked(ctx, subText, subSize * 0.22) : 0;

      const totalW = Math.max(mainW, subTrackedW) + fontSize * 0.2;
      const totalH = fontSize * 1.05 + (subText ? subSize * 2.0 : 0);

      if (drawNow) {
        ctx.textAlign = 'center';
        ctx.textBaseline = 'middle';
        ctx.fillStyle = colors.primary;
        ctx.font = `400 ${fontSize}px ${fontFamily}`;
        ctx.fillText(mainText, 0, subText ? -subSize * 0.85 : 0);

        if (subText) {
          ctx.fillStyle = colors.secondary;
          ctx.font = `500 ${subSize}px 'Inter', 'Noto Sans SC', sans-serif`;
          drawTracked(ctx, subText, 0, fontSize * 0.42, subSize * 0.22, 'center');
        }
      }
      return { width: totalW, height: totalH };
    }

    case 'cinnabar-seal': {
      const chars = Array.from(mainText.replace(/\s+/g, '')).slice(0, 4);
      const count = chars.length;
      const boxW = Math.round(baseSize * (count <= 2 ? 0.62 : 1.05));
      const boxH = Math.round(baseSize * (count === 1 ? 0.62 : 1.05));
      const radius = Math.max(3, Math.round(boxW * 0.08));
      const sealRed = wm.colorMode === 'auto' ? '#BA322A' : colors.primary;
      const isFilled = wm.sealStyle === 'filled';

      if (drawNow) {
        const x = -boxW / 2;
        const y = -boxH / 2;
        ctx.save();
        ctx.beginPath();
        ctx.roundRect(x, y, boxW, boxH, radius);
        if (isFilled) {
          ctx.fillStyle = sealRed;
          ctx.fill();
          const inset = Math.max(2, Math.round(boxW * 0.065));
          ctx.strokeStyle = 'rgba(255, 248, 238, 0.42)';
          ctx.lineWidth = Math.max(1, Math.round(boxW * 0.022));
          ctx.beginPath();
          ctx.roundRect(x + inset, y + inset, boxW - inset * 2, boxH - inset * 2, Math.max(1, radius * 0.6));
          ctx.stroke();
        } else {
          ctx.strokeStyle = sealRed;
          ctx.lineWidth = Math.max(2, Math.round(boxW * 0.055));
          ctx.stroke();
        }

        ctx.fillStyle = isFilled ? '#FAF5EC' : sealRed;
        ctx.textAlign = 'center';
        ctx.textBaseline = 'middle';
        const sealFont = `'Noto Serif SC', 'Ma Shan Zheng', 'STSong', 'SimSun', serif`;

        if (count === 1) {
          ctx.font = `600 ${Math.round(boxW * 0.56)}px ${sealFont}`;
          ctx.fillText(chars[0], 0, 1);
        } else if (count === 2) {
          ctx.font = `600 ${Math.round(boxW * 0.52)}px ${sealFont}`;
          ctx.fillText(chars[0], 0, -boxH * 0.21);
          ctx.fillText(chars[1], 0, boxH * 0.22);
        } else {
          ctx.font = `600 ${Math.round(boxW * 0.36)}px ${sealFont}`;
          const coords: Array<[number, number]> = [
            [boxW * 0.21, -boxH * 0.21],
            [boxW * 0.21, boxH * 0.22],
            [-boxW * 0.21, -boxH * 0.21],
            [-boxW * 0.21, boxH * 0.22],
          ];
          for (let i = 0; i < count; i++) {
            ctx.fillText(chars[i], coords[i][0], coords[i][1]);
          }
        }

        if (isFilled) {
          ctx.fillStyle = 'rgba(255, 250, 240, 0.14)';
          for (let i = 0; i < 12; i++) {
            const sx = x + (((i * 37) % 90) / 100) * boxW;
            const sy = y + (((i * 53) % 90) / 100) * boxH;
            ctx.fillRect(sx, sy, Math.max(1, boxW * 0.025), Math.max(1, boxW * 0.02));
          }
        }
        ctx.restore();
      }
      return { width: boxW, height: boxH };
    }

    case 'minimal-mark': {
      const displayMain = mainText.toUpperCase();
      const mainSize = Math.round(baseSize * 0.32);
      const subSize = Math.round(baseSize * 0.2);
      const trackMain = mainSize * 0.22;
      const trackSub = subSize * 0.24;

      ctx.font = `600 ${mainSize}px 'Inter', 'Noto Sans SC', sans-serif`;
      const wMain = measureTracked(ctx, displayMain, trackMain);
      ctx.font = `400 ${subSize}px 'Inter', 'Noto Sans SC', sans-serif`;
      const wSub = subText ? measureTracked(ctx, subText.toUpperCase(), trackSub) : 0;

      const ruleW = Math.round(baseSize * 0.36);
      const gap = Math.round(baseSize * 0.14);
      const totalW = Math.max(wMain + ruleW + gap, wSub);
      const totalH = mainSize * 1.4 + (subText ? subSize * 1.8 : 0);

      if (drawNow) {
        ctx.textBaseline = 'middle';
        const topY = subText ? -subSize * 0.75 : 0;
        const leftEdge = -totalW / 2;

        ctx.fillStyle = colors.secondary;
        ctx.fillRect(leftEdge, topY - 0.75, ruleW, Math.max(1.2, mainSize * 0.08));

        ctx.fillStyle = colors.primary;
        ctx.font = `600 ${mainSize}px 'Inter', 'Noto Sans SC', sans-serif`;
        drawTracked(ctx, displayMain, leftEdge + ruleW + gap, topY, trackMain, 'left');

        if (subText) {
          ctx.fillStyle = colors.secondary;
          ctx.font = `400 ${subSize}px 'Inter', 'Noto Sans SC', sans-serif`;
          drawTracked(ctx, subText.toUpperCase(), leftEdge, mainSize * 0.72, trackSub, 'left');
        }
      }
      return { width: totalW, height: totalH };
    }

    case 'studio-stamp': {
      const diameter = Math.round(baseSize * 1.55);
      const rOuter = diameter / 2;
      const rInner = rOuter * 0.72;

      if (drawNow) {
        ctx.save();
        ctx.strokeStyle = colors.primary;
        ctx.fillStyle = colors.primary;

        ctx.lineWidth = Math.max(1.5, diameter * 0.018);
        ctx.beginPath();
        ctx.arc(0, 0, rOuter, 0, Math.PI * 2);
        ctx.stroke();

        ctx.lineWidth = Math.max(1, diameter * 0.009);
        ctx.globalAlpha *= 0.65;
        ctx.beginPath();
        ctx.arc(0, 0, rInner, 0, Math.PI * 2);
        ctx.stroke();
        ctx.globalAlpha = wm.opacity;

        const arcFontSize = Math.max(9, Math.round(diameter * 0.1));
        ctx.font = `600 ${arcFontSize}px 'Inter', 'Noto Sans SC', sans-serif`;
        const topLabel = mainText.toUpperCase().slice(0, 18);
        const topSpan = Math.min(Math.PI * 0.78, Math.max(Math.PI * 0.34, topLabel.length * 0.14));
        drawArcText(ctx, topLabel, (rOuter + rInner) * 0.5, -topSpan / 2, topSpan / 2, false);

        const botLabel = (subText || 'ARCHIVE · 2026').toUpperCase().slice(0, 18);
        const botSpan = Math.min(Math.PI * 0.72, Math.max(Math.PI * 0.32, botLabel.length * 0.13));
        drawArcText(ctx, botLabel, (rOuter + rInner) * 0.5, -botSpan / 2, botSpan / 2, true);

        const dotR = Math.max(1.5, diameter * 0.018);
        ctx.beginPath();
        ctx.arc(-((rOuter + rInner) * 0.5), 0, dotR, 0, Math.PI * 2);
        ctx.arc((rOuter + rInner) * 0.5, 0, dotR, 0, Math.PI * 2);
        ctx.fill();

        const initials =
          Array.from(mainText.replace(/[^A-Za-z0-9\u4e00-\u9fff]/g, ''))
            .slice(0, 2)
            .join('')
            .toUpperCase() || 'FC';
        const centerSize = Math.round(diameter * 0.24);
        ctx.font = `600 ${centerSize}px 'Playfair Display', 'Noto Serif SC', serif`;
        ctx.textAlign = 'center';
        ctx.textBaseline = 'middle';
        ctx.fillText(initials, 0, 1);
        ctx.restore();
      }
      return { width: diameter, height: diameter };
    }

    case 'film-date-stamp': {
      const dateStr = wm.text.trim() && /\d/.test(wm.text) ? wm.text.trim() : formatFilmDate(photo, wm.text);
      const fontSize = Math.round(baseSize * 0.44);
      ctx.font = `600 ${fontSize}px 'JetBrains Mono', 'Consolas', monospace`;
      const track = fontSize * 0.12;
      const tw = measureTracked(ctx, dateStr, track);

      if (drawNow) {
        ctx.save();
        const glowColor = wm.colorMode === 'auto' ? '#FF5829' : colors.primary;
        ctx.font = `600 ${fontSize}px 'JetBrains Mono', 'Consolas', monospace`;
        ctx.textBaseline = 'middle';

        ctx.shadowColor = glowColor;
        ctx.shadowBlur = Math.round(fontSize * 0.42);
        ctx.fillStyle = glowColor;
        drawTracked(ctx, dateStr, 0, 0, track, 'center');

        ctx.shadowBlur = Math.round(fontSize * 0.12);
        ctx.fillStyle = wm.colorMode === 'auto' ? '#FFAE7A' : colors.primary;
        drawTracked(ctx, dateStr, 0, 0, track, 'center');
        ctx.restore();
      }
      return { width: tw + fontSize * 0.25, height: fontSize * 1.25 };
    }

    case 'vertical-poem': {
      const chars = Array.from(mainText.replace(/\s+/g, '')).slice(0, 12);
      const isCjk = hasCJK(mainText);
      const charSize = Math.round(baseSize * 0.44);
      const lineStep = Math.round(charSize * 1.22);
      const miniSeal = Math.round(charSize * 0.62);
      const textH = chars.length * lineStep;
      const totalH = textH + miniSeal * 1.65;
      const totalW = Math.round(charSize * 1.4);

      if (drawNow) {
        ctx.save();
        ctx.fillStyle = colors.primary;
        ctx.textAlign = 'center';
        ctx.textBaseline = 'middle';
        const fontFam = isCjk
          ? `'Noto Serif SC', 'Ma Shan Zheng', 'STSong', serif`
          : `'Playfair Display', Georgia, serif`;
        ctx.font = `500 ${charSize}px ${fontFam}`;

        let cy = -totalH / 2 + charSize * 0.6;
        for (const ch of chars) {
          ctx.fillText(ch, 0, cy);
          cy += lineStep;
        }

        const sealY = cy + miniSeal * 0.25;
        ctx.fillStyle = '#BA322A';
        ctx.beginPath();
        ctx.roundRect(-miniSeal / 2, sealY - miniSeal / 2, miniSeal, miniSeal, Math.max(2, miniSeal * 0.16));
        ctx.fill();

        ctx.fillStyle = '#FAF5EC';
        ctx.font = `600 ${Math.round(miniSeal * 0.58)}px 'Noto Serif SC', serif`;
        ctx.fillText(subText ? Array.from(subText)[0] : '印', 0, sealY + 0.5);
        ctx.restore();
      }
      return { width: totalW, height: totalH };
    }

    case 'custom-image': {
      if (!customImg) return { width: 0, height: 0 };
      const ratio = customImg.naturalWidth / Math.max(1, customImg.naturalHeight);
      const drawH = Math.round(baseSize * 1.15);
      const drawW = Math.round(drawH * ratio);
      if (drawNow) {
        ctx.drawImage(customImg, -drawW / 2, -drawH / 2, drawW, drawH);
      }
      return { width: drawW, height: drawH };
    }
  }
}

/**
 * Renders the Artistic / Brand / Gallery Watermark onto the photograph area of the Canvas.
 */
export async function renderArtisticWatermark(
  ctx: CanvasRenderingContext2D,
  L: ComputedLayout,
  photo: PhotoItem,
  settings: FrameSettings
): Promise<void> {
  const wm = settings.watermark;
  if (!wm?.enabled) return;

  let customImg: HTMLImageElement | null = null;
  if (wm.style === 'custom-image') {
    if (!wm.customImageUrl) return;
    customImg = await loadCustomWatermarkImage(wm.customImageUrl).catch(() => null);
    if (!customImg) return;
  }

  const shortEdge = Math.min(L.photoWidth, L.photoHeight);
  const baseSize = Math.max(22, shortEdge * 0.068 * wm.scale);
  const localLum = sampleLocalLuminance(photo.image, wm.position);
  const colors = resolveWatermarkColor(wm, localLum);

  // Load official brand SVG logo for smartphone watermark formats (`shot-on-brand`, `live-capsule`)
  let brandLogo: BrandLogoAsset | null = null;
  if (wm.style === 'shot-on-brand' || wm.style === 'live-capsule') {
    const isDarkSurface = wm.style === 'live-capsule' ? true : colors.isLightInk;
    brandLogo = await loadLogoImage(
      settings.logoId,
      photo.detectedLogoId,
      isDarkSurface,
      settings.logoTone,
      settings.customLogoDataUrl
    ).catch(() => null);
  }

  ctx.save();
  ctx.beginPath();
  if (L.photoRadiusPx > 0) {
    ctx.roundRect(L.photoX, L.photoY, L.photoWidth, L.photoHeight, L.photoRadiusPx);
  } else {
    ctx.rect(L.photoX, L.photoY, L.photoWidth, L.photoHeight);
  }
  ctx.clip();

  const applyShadowIfEnabled = () => {
    if (
      wm.dropShadow &&
      wm.style !== 'film-date-stamp' &&
      wm.style !== 'cinnabar-seal' &&
      wm.style !== 'live-capsule'
    ) {
      ctx.shadowColor = colors.isLightInk ? 'rgba(0,0,0,0.45)' : 'rgba(255,255,255,0.38)';
      ctx.shadowBlur = Math.max(4, Math.round(baseSize * 0.16));
      ctx.shadowOffsetX = 0;
      ctx.shadowOffsetY = Math.max(1, Math.round(baseSize * 0.04));
    }
  };

  if (wm.position === 'tiled') {
    const dims = measureAndDrawStamp(
      ctx,
      wm,
      settings,
      photo,
      baseSize * 0.84,
      colors,
      customImg,
      brandLogo,
      false
    );
    const stepX = Math.max(160, Math.round(dims.width * 1.9));
    const stepY = Math.max(130, Math.round(dims.height * 2.5));
    const rotRad = ((wm.rotation || -22) * Math.PI) / 180;

    ctx.globalAlpha = Math.min(0.45, wm.opacity * 0.45);
    applyShadowIfEnabled();

    const cols = Math.ceil(L.photoWidth / stepX) + 2;
    const rows = Math.ceil(L.photoHeight / stepY) + 2;

    for (let r = -1; r < rows; r++) {
      for (let c = -1; c < cols; c++) {
        const cx = L.photoX + c * stepX + (r % 2 === 0 ? 0 : stepX * 0.5);
        const cy = L.photoY + r * stepY;
        ctx.save();
        ctx.translate(cx, cy);
        ctx.rotate(rotRad);
        measureAndDrawStamp(
          ctx,
          wm,
          settings,
          photo,
          baseSize * 0.84,
          colors,
          customImg,
          brandLogo,
          true
        );
        ctx.restore();
      }
    }
  } else {
    const anchor = getAnchor(L, wm);
    const dims = measureAndDrawStamp(
      ctx,
      wm,
      settings,
      photo,
      baseSize,
      colors,
      customImg,
      brandLogo,
      false
    );

    let centerX = anchor.x;
    let centerY = anchor.y;
    if (anchor.hAlign === 'left') centerX += dims.width / 2;
    else if (anchor.hAlign === 'right') centerX -= dims.width / 2;

    if (anchor.vAlign === 'top') centerY += dims.height / 2;
    else if (anchor.vAlign === 'bottom') centerY -= dims.height / 2;

    ctx.globalAlpha = wm.opacity;
    applyShadowIfEnabled();

    ctx.save();
    ctx.translate(centerX, centerY);
    if (Math.abs(wm.rotation) > 0.1) {
      ctx.rotate((wm.rotation * Math.PI) / 180);
    }
    measureAndDrawStamp(
      ctx,
      wm,
      settings,
      photo,
      baseSize,
      colors,
      customImg,
      brandLogo,
      true
    );
    ctx.restore();
  }

  ctx.restore();
}
