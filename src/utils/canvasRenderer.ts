import { loadLogoImage } from '../data/logos';
import type {
  ExifData,
  FontTheme,
  FrameSettings,
  PhotoItem,
  SeparatorStyle,
} from '../types/frame';
import { formatDateValue } from './exifParser';
import { formatRatioApprox } from './imageAnalyzer';
import {
  computeFrameLayout,
  resolveFrameColors,
  type ComputedLayout,
  type ResolvedColors,
} from './layoutEngine';
import { renderArtisticWatermark } from './watermarkRenderer';

export interface RenderResult {
  layout: ComputedLayout;
  canvasWidth: number;
  canvasHeight: number;
}

function getFontFamilies(theme: FontTheme): { primary: string; secondary: string; specs: string } {
  switch (theme) {
    case 'gallery-serif':
      return {
        primary: `'Playfair Display', 'Noto Serif SC', 'Georgia', serif`,
        secondary: `'Inter', 'Noto Sans SC', sans-serif`,
        specs: `'Inter', 'Noto Sans SC', sans-serif`,
      };
    case 'tech-mono':
      return {
        primary: `'Inter', 'Noto Sans SC', sans-serif`,
        secondary: `'JetBrains Mono', 'Consolas', monospace`,
        specs: `'JetBrains Mono', 'Consolas', monospace`,
      };
    case 'modern-sans':
    default:
      return {
        primary: `'Inter', 'Noto Sans SC', -apple-system, sans-serif`,
        secondary: `'Inter', 'Noto Sans SC', -apple-system, sans-serif`,
        specs: `'Inter', 'Noto Sans SC', -apple-system, sans-serif`,
      };
  }
}

function getSeparatorString(style: SeparatorStyle): string {
  switch (style) {
    case 'dot':
      return '  ·  ';
    case 'pipe':
      return '  |  ';
    case 'slash':
      return '  /  ';
    case 'space':
      return '    ';
  }
}

function measureTrackedText(
  ctx: CanvasRenderingContext2D,
  text: string,
  trackingPx: number
): number {
  if (!text) return 0;
  if (Math.abs(trackingPx) < 0.05) return ctx.measureText(text).width;
  let width = 0;
  const chars = Array.from(text);
  for (let i = 0; i < chars.length; i++) {
    width += ctx.measureText(chars[i]).width;
    if (i < chars.length - 1) width += trackingPx;
  }
  return width;
}

function drawTrackedText(
  ctx: CanvasRenderingContext2D,
  text: string,
  x: number,
  y: number,
  trackingPx: number,
  align: 'left' | 'center' | 'right' = 'left'
): void {
  if (!text) return;
  if (Math.abs(trackingPx) < 0.05) {
    ctx.textAlign = align;
    ctx.fillText(text, x, y);
    return;
  }

  const totalWidth = measureTrackedText(ctx, text, trackingPx);
  let cursorX = x;
  if (align === 'center') cursorX = x - totalWidth / 2;
  else if (align === 'right') cursorX = x - totalWidth;

  ctx.textAlign = 'left';
  const chars = Array.from(text);
  for (let i = 0; i < chars.length; i++) {
    ctx.fillText(chars[i], cursorX, y);
    cursorX += ctx.measureText(chars[i]).width + trackingPx;
  }
}

function buildTextContent(exif: ExifData, settings: FrameSettings) {
  const f = settings.fields;
  const sep = getSeparatorString(settings.separator);

  const focalStr = f.focalLength
    ? f.prefer35mmFocal && exif.focalLength35mm
      ? exif.focalLength35mm
      : exif.focalLength || exif.focalLength35mm
    : '';

  const specParts: string[] = [];
  if (focalStr) specParts.push(focalStr);
  if (f.aperture && exif.aperture) specParts.push(exif.aperture);
  if (f.shutterSpeed && exif.shutterSpeed) specParts.push(exif.shutterSpeed);
  if (f.iso && exif.iso) specParts.push(exif.iso);
  if (f.exposureBias && exif.exposureBias) specParts.push(exif.exposureBias);

  let specsLine = specParts.join(sep);
  if (settings.uppercaseSpecs) {
    specsLine = specsLine.toUpperCase();
  }

  const cameraLine = f.camera ? exif.model.trim() : '';
  const lensLine = f.lens ? exif.lens.trim() : '';
  const dateLine = f.dateTaken
    ? formatDateValue(exif.rawDate, exif.dateTaken.trim(), settings.dateFormat)
    : '';
  const titleLine = f.customTitle ? exif.customTitle.trim() : '';
  const subtitleLine = f.customSubtitle ? exif.customSubtitle.trim() : '';

  return { cameraLine, lensLine, specsLine, dateLine, titleLine, subtitleLine };
}

function roundedRectPath(
  ctx: CanvasRenderingContext2D,
  x: number,
  y: number,
  w: number,
  h: number,
  r: number
) {
  const radius = Math.min(r, w / 2, h / 2);
  ctx.beginPath();
  ctx.moveTo(x + radius, y);
  ctx.arcTo(x + w, y, x + w, y + h, radius);
  ctx.arcTo(x + w, y + h, x, y + h, radius);
  ctx.arcTo(x, y + h, x, y, radius);
  ctx.arcTo(x, y, x + w, y, radius);
  ctx.closePath();
}

// Cached tactile fine-art paper / film grain tile for fast high-res rendering
let grainTileCanvas: HTMLCanvasElement | null = null;
function getGrainPattern(ctx: CanvasRenderingContext2D): CanvasPattern | null {
  if (!grainTileCanvas) {
    const size = 160;
    grainTileCanvas = document.createElement('canvas');
    grainTileCanvas.width = size;
    grainTileCanvas.height = size;
    const gctx = grainTileCanvas.getContext('2d');
    if (gctx) {
      const img = gctx.createImageData(size, size);
      let seed = 1337;
      const rand = () => {
        seed = (seed * 16807) % 2147483647;
        return (seed - 1) / 2147483646;
      };
      for (let i = 0; i < img.data.length; i += 4) {
        const v = rand() > 0.5 ? 255 : 0;
        const alpha = Math.floor(rand() * 22);
        img.data[i] = v;
        img.data[i + 1] = v;
        img.data[i + 2] = v;
        img.data[i + 3] = alpha;
      }
      gctx.putImageData(img, 0, 0);
    }
  }
  return ctx.createPattern(grainTileCanvas, 'repeat');
}

function drawPaletteSwatches(
  ctx: CanvasRenderingContext2D,
  swatches: string[],
  x: number,
  yCenter: number,
  dotRadius: number,
  align: 'left' | 'center' | 'right',
  isDarkBg: boolean
): number {
  if (swatches.length === 0) return 0;
  const gap = dotRadius * 1.15;
  const totalW = swatches.length * dotRadius * 2 + (swatches.length - 1) * gap;
  let startX = x;
  if (align === 'center') startX = x - totalW / 2;
  else if (align === 'right') startX = x - totalW;

  ctx.save();
  for (let i = 0; i < swatches.length; i++) {
    const cx = startX + dotRadius + i * (dotRadius * 2 + gap);
    ctx.beginPath();
    ctx.arc(cx, yCenter, dotRadius, 0, Math.PI * 2);
    ctx.fillStyle = swatches[i];
    ctx.fill();
    ctx.strokeStyle = isDarkBg ? 'rgba(255,255,255,0.22)' : 'rgba(0,0,0,0.14)';
    ctx.lineWidth = Math.max(1, dotRadius * 0.14);
    ctx.stroke();
  }
  ctx.restore();
  return totalW;
}

function drawDecorations(
  ctx: CanvasRenderingContext2D,
  L: ComputedLayout,
  settings: FrameSettings,
  colors: ResolvedColors
) {
  const lineW = Math.max(1, L.innerStrokeWidth);
  ctx.save();
  ctx.strokeStyle = colors.ruleColor;
  ctx.lineWidth = lineW;

  if (settings.decoration === 'outer-keyline') {
    const baseInset = L.outerFrameWidth > 0 ? L.outerFrameWidth + Math.round((L.marginTop - L.outerFrameWidth) * 0.42) : Math.round(Math.min(L.marginTop, L.marginLeft || L.marginTop) * 0.42);
    if (baseInset >= 6) {
      ctx.strokeRect(
        baseInset + lineW / 2,
        baseInset + lineW / 2,
        L.canvasWidth - baseInset * 2 - lineW,
        L.canvasHeight - baseInset * 2 - lineW
      );
    }
  } else if (settings.decoration === 'double-mat') {
    const pad = Math.round(Math.min(L.marginTop, L.marginLeft || L.marginTop) * 0.19);
    if (pad >= 4) {
      ctx.strokeRect(
        L.photoX - pad,
        L.photoY - pad,
        L.photoWidth + pad * 2,
        L.photoHeight + pad * 2
      );
    }
  } else if (settings.decoration === 'viewfinder-marks') {
    const offset = Math.round(Math.max(8, Math.min(L.marginTop, L.marginLeft || L.marginTop) * 0.24));
    const arm = Math.round(Math.max(10, L.opticalUnit * 0.18));
    if (L.marginLeft >= offset + 2 && L.marginTop >= offset + 2) {
      ctx.strokeStyle = colors.isDarkBg ? 'rgba(255,255,255,0.28)' : 'rgba(20,22,26,0.26)';
      ctx.lineWidth = Math.max(1.2, lineW * 1.15);
      const corners = [
        [L.photoX - offset, L.photoY - offset, 1, 1],
        [L.photoX + L.photoWidth + offset, L.photoY - offset, -1, 1],
        [L.photoX - offset, L.photoY + L.photoHeight + offset, 1, -1],
        [L.photoX + L.photoWidth + offset, L.photoY + L.photoHeight + offset, -1, -1],
      ];
      for (const [cx, cy, dx, dy] of corners) {
        ctx.beginPath();
        ctx.moveTo(cx + dx * arm, cy);
        ctx.lineTo(cx, cy);
        ctx.lineTo(cx, cy + dy * arm);
        ctx.stroke();
      }
    }
  } else if (settings.decoration === 'footer-rule' && !L.isSideSpine && L.footerHeight > 0) {
    const ruleY = Math.round(L.footerY + L.footerHeight * 0.08);
    ctx.beginPath();
    ctx.moveTo(L.footerX, ruleY);
    ctx.lineTo(L.footerX + L.footerWidth, ruleY);
    ctx.stroke();
  }

  ctx.restore();
}

function drawFilmRebateAccents(
  ctx: CanvasRenderingContext2D,
  L: ComputedLayout,
  photo: PhotoItem,
  colors: ResolvedColors
) {
  // Subtle authentic darkroom film rebate edge codes along top margin
  const topH = L.marginTop;
  if (topH < 18) return;
  ctx.save();
  const fontSize = Math.max(10, Math.round(topH * 0.26));
  const y = Math.round(topH * 0.5);
  ctx.font = `500 ${fontSize}px 'JetBrains Mono', 'Consolas', monospace`;
  ctx.fillStyle = colors.mutedTextColor;
  ctx.textBaseline = 'middle';

  const filmStock = /nikon/i.test(photo.exif.make)
    ? 'NIKON DIGITAL ARCHIVE · 400'
    : /vivo/i.test(photo.exif.make)
      ? 'ZEISS OPTICS · PORTRA T*'
      : 'FINE ART NEGATIVE · 400';

  drawTrackedText(ctx, '▶  36A', L.photoX, y, fontSize * 0.1, 'left');
  drawTrackedText(ctx, filmStock, L.photoX + L.photoWidth * 0.5, y, fontSize * 0.12, 'center');
  drawTrackedText(ctx, '37  ◀', L.photoX + L.photoWidth, y, fontSize * 0.1, 'right');

  // Subtle horizontal edge-tick dots on side rebates
  if (L.marginLeft > 20) {
    ctx.fillStyle = 'rgba(255,255,255,0.06)';
    const holeW = Math.max(4, Math.round(L.marginLeft * 0.24));
    const holeH = Math.round(holeW * 1.45);
    const count = Math.max(4, Math.min(10, Math.round(L.photoHeight / (holeH * 3.8))));
    const step = L.photoHeight / (count + 1);
    for (let i = 1; i <= count; i++) {
      const hy = L.photoY + step * i - holeH / 2;
      roundedRectPath(ctx, L.marginLeft * 0.36, hy, holeW, holeH, 2);
      ctx.fill();
      roundedRectPath(
        ctx,
        L.photoX + L.photoWidth + L.marginRight * 0.64 - holeW,
        hy,
        holeW,
        holeH,
        2
      );
      ctx.fill();
    }
  }
  ctx.restore();
}

/**
 * High-precision full-resolution Canvas 2D fine-art photo frame renderer.
 */
export async function renderFramedPhoto(
  canvas: HTMLCanvasElement,
  photo: PhotoItem,
  settings: FrameSettings,
  maxRenderLongEdge = 0
): Promise<RenderResult> {
  const textData = buildTextContent(photo.exif, settings);
  const colors = resolveFrameColors(settings, photo.toneProfile);

  const logoObj = settings.fields.logo
    ? await loadLogoImage(
        settings.logoId,
        photo.detectedLogoId,
        colors.isDarkBg,
        settings.logoTone,
        settings.customLogoDataUrl
      ).catch(() => null)
    : null;

  const hasAnyFooterContent = Boolean(
    logoObj ||
      textData.cameraLine ||
      textData.lensLine ||
      textData.specsLine ||
      textData.dateLine ||
      textData.titleLine ||
      textData.subtitleLine ||
      settings.showPaletteDots
  );

  const fullLayout = computeFrameLayout(
    photo.width,
    photo.height,
    photo.aspectBucket,
    settings,
    hasAnyFooterContent
  );

  const longEdge = Math.max(fullLayout.canvasWidth, fullLayout.canvasHeight);
  const scale =
    maxRenderLongEdge > 0 && longEdge > maxRenderLongEdge ? maxRenderLongEdge / longEdge : 1;

  const cw = Math.max(1, Math.round(fullLayout.canvasWidth * scale));
  const ch = Math.max(1, Math.round(fullLayout.canvasHeight * scale));

  canvas.width = cw;
  canvas.height = ch;

  const ctx = canvas.getContext('2d');
  if (!ctx) {
    return { layout: fullLayout, canvasWidth: cw, canvasHeight: ch };
  }

  ctx.save();
  ctx.scale(scale, scale);
  ctx.imageSmoothingEnabled = true;
  ctx.imageSmoothingQuality = 'high';

  const L = fullLayout;

  // Pure Watermark Mode (frameEnabled === false): 100% original image + watermark only!
  if (!settings.frameEnabled) {
    ctx.drawImage(photo.image, 0, 0, photo.width, photo.height);
    if (settings.watermark?.enabled) {
      await renderArtisticWatermark(ctx, L, photo, settings);
    }
    ctx.restore();
    return { layout: fullLayout, canvasWidth: cw, canvasHeight: ch };
  }

  // 1. Background Fill (Solid, Museum Paper Gradient, Postage Stamp, or Ambient Gaussian Blur)
  if (settings.frameStyle === 'ambient-blur' || settings.frameStyle === 'glass-card') {
    ctx.fillStyle = '#0D0E12';
    ctx.fillRect(0, 0, L.canvasWidth, L.canvasHeight);

    const blurCanvas = document.createElement('canvas');
    const blurW = 260;
    const blurH = Math.max(80, Math.round((L.canvasHeight / L.canvasWidth) * blurW));
    blurCanvas.width = blurW;
    blurCanvas.height = blurH;
    const bctx = blurCanvas.getContext('2d');
    if (bctx) {
      const scaledBlur = Math.max(6, Math.round((settings.blurRadius / 100) * 28));
      bctx.filter = `blur(${scaledBlur}px) saturate(1.22) brightness(${settings.blurBrightness})`;
      const overscan = 1.28;
      const imgRatio = photo.width / photo.height;
      const boxRatio = blurW / blurH;
      let drawW = blurW * overscan;
      let drawH = blurH * overscan;
      if (imgRatio > boxRatio) drawW = drawH * imgRatio;
      else drawH = drawW / imgRatio;
      bctx.drawImage(photo.image, (blurW - drawW) / 2, (blurH - drawH) / 2, drawW, drawH);
      ctx.drawImage(blurCanvas, 0, 0, L.canvasWidth, L.canvasHeight);
    }

    // Soft editorial vignette so typography floats cleanly
    const vig = ctx.createLinearGradient(0, 0, 0, L.canvasHeight);
    vig.addColorStop(0, 'rgba(0,0,0,0.08)');
    vig.addColorStop(0.68, 'rgba(0,0,0,0.03)');
    vig.addColorStop(1, 'rgba(0,0,0,0.32)');
    ctx.fillStyle = vig;
    ctx.fillRect(0, 0, L.canvasWidth, L.canvasHeight);
  } else if (settings.frameStyle === 'postage-stamp') {
    // Vintage Postage Stamp scalloped perforated card over subtle archival desk backdrop
    const deskBg = colors.isDarkBg ? '#191A1F' : '#E3DFD6';
    ctx.fillStyle = deskBg;
    ctx.fillRect(0, 0, L.canvasWidth, L.canvasHeight);

    const inset = Math.max(12, L.outerFrameWidth);
    const sx = inset;
    const sy = inset;
    const sw = L.canvasWidth - inset * 2;
    const sh = L.canvasHeight - inset * 2;
    const toothR = Math.max(6, Math.round(Math.min(sw, sh) * 0.0135));
    const step = toothR * 2.8;

    // Soft drop shadow behind stamp paper
    ctx.save();
    ctx.shadowColor = 'rgba(0, 0, 0, 0.24)';
    ctx.shadowBlur = Math.round(inset * 1.4);
    ctx.shadowOffsetY = Math.round(inset * 0.35);
    ctx.fillStyle = colors.bgColor;
    ctx.fillRect(sx, sy, sw, sh);
    ctx.restore();

    // Carve semicircular postal perforations along all 4 edges using deskBg
    ctx.save();
    ctx.fillStyle = deskBg;
    const countX = Math.max(8, Math.round(sw / step));
    const stepX = sw / countX;
    for (let i = 0; i <= countX; i++) {
      const px = sx + i * stepX;
      ctx.beginPath();
      ctx.arc(px, sy, toothR, 0, Math.PI * 2);
      ctx.arc(px, sy + sh, toothR, 0, Math.PI * 2);
      ctx.fill();
    }
    const countY = Math.max(8, Math.round(sh / step));
    const stepY = sh / countY;
    for (let j = 1; j < countY; j++) {
      const py = sy + j * stepY;
      ctx.beginPath();
      ctx.arc(sx, py, toothR, 0, Math.PI * 2);
      ctx.arc(sx + sw, py, toothR, 0, Math.PI * 2);
      ctx.fill();
    }
    ctx.restore();
  } else if (settings.frameStyle !== 'overlay-glass') {
    ctx.fillStyle = colors.bgColor;
    ctx.fillRect(0, 0, L.canvasWidth, L.canvasHeight);

    // Subtle directional paper lighting on gallery / archival frames
    if (
      (settings.frameStyle === 'museum-mat' ||
        settings.frameStyle === 'gallery-frame' ||
        settings.frameStyle === 'magazine-cover' ||
        settings.frameStyle === 'editorial-offset' ||
        settings.frameStyle === 'gallery-side' ||
        settings.frameStyle === 'polaroid-print') &&
      !colors.isDarkBg
    ) {
      const paperLight = ctx.createLinearGradient(0, 0, L.canvasWidth, L.canvasHeight);
      paperLight.addColorStop(0, 'rgba(255,255,255,0.24)');
      paperLight.addColorStop(0.55, 'rgba(255,255,255,0.0)');
      paperLight.addColorStop(1, 'rgba(0,0,0,0.035)');
      ctx.fillStyle = paperLight;
      ctx.fillRect(0, 0, L.canvasWidth, L.canvasHeight);
    }
  }

  // 2. Tactile Fine-Art Paper / Film Grain Texture
  if (settings.paperGrain > 0.01 && settings.frameStyle !== 'overlay-glass') {
    const pattern = getGrainPattern(ctx);
    if (pattern) {
      ctx.save();
      ctx.globalAlpha = settings.paperGrain * (colors.isDarkBg ? 0.55 : 0.42);
      ctx.fillStyle = pattern;
      ctx.fillRect(0, 0, L.canvasWidth, L.canvasHeight);
      ctx.restore();
    }
  }

  // 2.5 Frosted Glass Card Container (glass-card mode)
  if (settings.frameStyle === 'glass-card' && L.glassCardRect) {
    const g = L.glassCardRect;
    // Outer ambient shadow behind the frosted glass plate
    ctx.save();
    ctx.shadowColor = 'rgba(0, 0, 0, 0.42)';
    ctx.shadowBlur = Math.round(L.opticalUnit * 0.55);
    ctx.shadowOffsetY = Math.round(L.opticalUnit * 0.16);
    roundedRectPath(ctx, g.x, g.y, g.w, g.h, g.r);
    ctx.fillStyle = colors.isDarkBg ? 'rgba(255, 255, 255, 0.13)' : 'rgba(255, 255, 255, 0.72)';
    ctx.fill();
    ctx.restore();

    // Subtle vertical glass sheen gradient
    ctx.save();
    roundedRectPath(ctx, g.x, g.y, g.w, g.h, g.r);
    const glassGrad = ctx.createLinearGradient(g.x, g.y, g.x, g.y + g.h);
    glassGrad.addColorStop(0, colors.isDarkBg ? 'rgba(255,255,255,0.16)' : 'rgba(255,255,255,0.55)');
    glassGrad.addColorStop(0.5, colors.isDarkBg ? 'rgba(255,255,255,0.05)' : 'rgba(255,255,255,0.18)');
    glassGrad.addColorStop(1, colors.isDarkBg ? 'rgba(255,255,255,0.10)' : 'rgba(255,255,255,0.38)');
    ctx.fillStyle = glassGrad;
    ctx.fill();

    // Specular frosted glass rim highlight
    const rimGrad = ctx.createLinearGradient(g.x, g.y, g.x + g.w, g.y + g.h);
    rimGrad.addColorStop(0, 'rgba(255, 255, 255, 0.42)');
    rimGrad.addColorStop(0.5, 'rgba(255, 255, 255, 0.16)');
    rimGrad.addColorStop(1, 'rgba(255, 255, 255, 0.30)');
    ctx.strokeStyle = rimGrad;
    ctx.lineWidth = Math.max(1.2, L.innerStrokeWidth * 1.25);
    ctx.stroke();
    ctx.restore();
  }

  // 2.6 Physical Gallery Outer Frame Molding (gallery-frame mode)
  if (settings.frameStyle === 'gallery-frame' && L.outerFrameWidth > 0) {
    const fw = L.outerFrameWidth;
    ctx.save();
    // Cast realistic inner shadow from outer frame onto the museum cotton mat
    ctx.save();
    ctx.strokeStyle = 'rgba(0,0,0,0.22)';
    ctx.lineWidth = Math.max(4, Math.round(fw * 0.42));
    ctx.shadowColor = 'rgba(0,0,0,0.32)';
    ctx.shadowBlur = Math.round(fw * 0.65);
    ctx.strokeRect(fw / 2, fw / 2, L.canvasWidth - fw, L.canvasHeight - fw);
    ctx.restore();

    // Solid architectural matte-black / obsidian museum frame bars
    ctx.fillStyle = '#18191D';
    ctx.fillRect(0, 0, L.canvasWidth, fw); // top
    ctx.fillRect(0, L.canvasHeight - fw, L.canvasWidth, fw); // bottom
    ctx.fillRect(0, 0, fw, L.canvasHeight); // left
    ctx.fillRect(L.canvasWidth - fw, 0, fw, L.canvasHeight); // right

    // Subtle wood/anodized-aluminum chamfer sheen along frame inner lip
    ctx.strokeStyle = 'rgba(255, 255, 255, 0.12)';
    ctx.lineWidth = Math.max(1, L.innerStrokeWidth);
    ctx.strokeRect(fw - 0.5, fw - 0.5, L.canvasWidth - fw * 2 + 1, L.canvasHeight - fw * 2 + 1);
    ctx.strokeStyle = 'rgba(255, 255, 255, 0.07)';
    ctx.strokeRect(1, 1, L.canvasWidth - 2, L.canvasHeight - 2);
    ctx.restore();
  }

  // 2.7 Magazine Editorial Header Masthead (magazine-cover mode)
  if (settings.frameStyle === 'magazine-cover' && L.headerBar) {
    const hb = L.headerBar;
    ctx.save();
    const hFont = Math.max(11, Math.round(hb.h * 0.24));
    const midY = hb.y + hb.h * 0.48;
    const yearStr = photo.exif.rawDate
      ? String(photo.exif.rawDate.getFullYear())
      : new Date().getFullYear().toString();
    const leftHead = (photo.exif.customSubtitle || `VISUAL JOURNAL · VOL. ${yearStr.slice(-2)}`).toUpperCase();
    const rightHead = `${formatRatioApprox(photo.aspectRatio)}  ·  ${(photo.exif.make || 'ARCHIVE').toUpperCase()}`;

    ctx.textBaseline = 'middle';
    ctx.font = `500 ${hFont}px 'Inter', 'Noto Sans SC', sans-serif`;
    ctx.fillStyle = colors.mutedTextColor;
    drawTrackedText(ctx, leftHead, hb.x, midY, hFont * 0.14, 'left');
    drawTrackedText(ctx, rightHead, hb.x + hb.w, midY, hFont * 0.14, 'right');

    // Crisp editorial hairline rule below masthead
    ctx.strokeStyle = colors.ruleColor;
    ctx.lineWidth = Math.max(1, L.innerStrokeWidth);
    const ruleY = Math.round(hb.y + hb.h * 0.8);
    ctx.beginPath();
    ctx.moveTo(hb.x, ruleY);
    ctx.lineTo(hb.x + hb.w, ruleY);
    ctx.stroke();
    ctx.restore();
  }

  // 2.8 National Geographic Iconic Golden-Yellow Portal Border (natgeo-portal mode)
  if (settings.frameStyle === 'natgeo-portal' && L.outerFrameWidth > 0) {
    const bw = L.outerFrameWidth;
    ctx.save();
    ctx.strokeStyle = '#FFCC00';
    ctx.lineWidth = bw;
    ctx.strokeRect(
      L.photoX - bw / 2,
      L.photoY - bw / 2,
      L.photoWidth + bw,
      L.photoHeight + bw
    );
    ctx.restore();
  }

  // 2.9 Camera EVF Viewfinder Top Telemetry Bar (viewfinder-hud mode)
  if (settings.frameStyle === 'viewfinder-hud' && L.marginTop > 18) {
    ctx.save();
    const hFont = Math.max(11, Math.round(L.marginTop * 0.28));
    const midY = Math.round(L.marginTop * 0.52);
    ctx.textBaseline = 'middle';
    ctx.font = `600 ${hFont}px 'JetBrains Mono', 'Consolas', monospace`;

    const dotR = Math.max(3.5, Math.round(hFont * 0.24));
    ctx.fillStyle = '#22C55E';
    ctx.beginPath();
    ctx.arc(L.photoX + dotR, midY, dotR, 0, Math.PI * 2);
    ctx.fill();

    ctx.fillStyle = '#E5E7EB';
    drawTrackedText(ctx, 'AF-S   RAW 14-BIT', L.photoX + dotR * 3.2, midY, hFont * 0.08, 'left');

    ctx.fillStyle = 'rgba(229, 231, 235, 0.65)';
    drawTrackedText(ctx, '-2  ·  ·  0  ·  ·  +2', L.photoX + L.photoWidth * 0.5, midY, hFont * 0.06, 'center');

    drawTrackedText(ctx, '[ 036 ]  98%', L.photoX + L.photoWidth, midY, hFont * 0.08, 'right');
    ctx.restore();
  }

  // 3. Dual-Layer Realistic Optical Drop Shadow (Contact + Ambient Diffusion)
  if (settings.photoShadow > 0.01 && (L.marginLeft > 0 || L.marginTop > 0)) {
    const drawShadowPass = (blurMul: number, yMul: number, alphaMul: number) => {
      ctx.save();
      ctx.shadowColor = `rgba(0, 0, 0, ${alphaMul * settings.photoShadow})`;
      ctx.shadowBlur = Math.round(L.opticalUnit * blurMul * settings.photoShadow);
      ctx.shadowOffsetX = 0;
      ctx.shadowOffsetY = Math.round(L.opticalUnit * yMul * settings.photoShadow);
      ctx.fillStyle = colors.isDarkBg ? '#000000' : '#FFFFFF';
      if (L.photoRadiusPx > 0) {
        roundedRectPath(ctx, L.photoX, L.photoY, L.photoWidth, L.photoHeight, L.photoRadiusPx);
        ctx.fill();
      } else {
        ctx.fillRect(L.photoX, L.photoY, L.photoWidth, L.photoHeight);
      }
      ctx.restore();
    };
    // Wide ambient diffusion shadow
    drawShadowPass(0.56, 0.2, 0.34);
    // Crisp tight contact shadow
    drawShadowPass(0.14, 0.05, 0.28);
  }

  // 4. Museum Mat Recessed Bevel Outer Cut (behind/around photo window)
  if (settings.matBevel && (L.marginLeft > 0 || L.marginTop > 0)) {
    const bw = Math.max(2, Math.round(L.opticalUnit * 0.026));
    ctx.save();
    // Subtle dark top/left bevel edge (shadow of mat cut)
    ctx.fillStyle = colors.isDarkBg ? 'rgba(0,0,0,0.65)' : 'rgba(60, 52, 40, 0.18)';
    ctx.fillRect(L.photoX - bw, L.photoY - bw, L.photoWidth + bw * 2, bw);
    ctx.fillRect(L.photoX - bw, L.photoY, bw, L.photoHeight + bw);
    // Subtle bright bottom/right bevel edge (catch-light of 45° cut paper core)
    ctx.fillStyle = colors.isDarkBg ? 'rgba(255,255,255,0.12)' : 'rgba(255, 255, 255, 0.82)';
    ctx.fillRect(L.photoX - bw, L.photoY + L.photoHeight, L.photoWidth + bw * 2, bw);
    ctx.fillRect(L.photoX + L.photoWidth, L.photoY - bw, bw, L.photoHeight + bw * 2);
    ctx.restore();
  }

  // 5. Draw Photograph
  ctx.save();
  if (L.photoRadiusPx > 0) {
    roundedRectPath(ctx, L.photoX, L.photoY, L.photoWidth, L.photoHeight, L.photoRadiusPx);
    ctx.clip();
  }
  ctx.drawImage(photo.image, L.photoX, L.photoY, L.photoWidth, L.photoHeight);

  // Subtle inner recessed shadow inside photo window when matBevel is on
  if (settings.matBevel) {
    const innerShadow = ctx.createLinearGradient(L.photoX, L.photoY, L.photoX, L.photoY + Math.max(8, L.opticalUnit * 0.14));
    innerShadow.addColorStop(0, 'rgba(0,0,0,0.16)');
    innerShadow.addColorStop(1, 'rgba(0,0,0,0)');
    ctx.fillStyle = innerShadow;
    ctx.fillRect(L.photoX, L.photoY, L.photoWidth, Math.max(8, L.opticalUnit * 0.14));
  }
  ctx.restore();

  // 5.4 Viewfinder Subtle In-Frame Focus Brackets & Center Reticle (viewfinder-hud mode)
  if (settings.frameStyle === 'viewfinder-hud') {
    ctx.save();
    const pad = Math.round(Math.min(L.photoWidth, L.photoHeight) * 0.04);
    const arm = Math.round(Math.min(L.photoWidth, L.photoHeight) * 0.036);
    ctx.strokeStyle = 'rgba(255, 255, 255, 0.34)';
    ctx.lineWidth = Math.max(1.2, L.innerStrokeWidth * 1.15);
    const corners = [
      [L.photoX + pad, L.photoY + pad, 1, 1],
      [L.photoX + L.photoWidth - pad, L.photoY + pad, -1, 1],
      [L.photoX + pad, L.photoY + L.photoHeight - pad, 1, -1],
      [L.photoX + L.photoWidth - pad, L.photoY + L.photoHeight - pad, -1, -1],
    ];
    for (const [cx, cy, dx, dy] of corners) {
      ctx.beginPath();
      ctx.moveTo(cx + dx * arm, cy);
      ctx.lineTo(cx, cy);
      ctx.lineTo(cx, cy + dy * arm);
      ctx.stroke();
    }
    const midX = L.photoX + L.photoWidth * 0.5;
    const midY = L.photoY + L.photoHeight * 0.5;
    const cr = Math.max(8, Math.round(arm * 0.55));
    ctx.strokeStyle = 'rgba(255, 255, 255, 0.2)';
    ctx.beginPath();
    ctx.moveTo(midX - cr, midY);
    ctx.lineTo(midX + cr, midY);
    ctx.moveTo(midX, midY - cr);
    ctx.lineTo(midX, midY + cr);
    ctx.stroke();
    ctx.restore();
  }

  // 5.5 Artistic Watermark rendered inside the photograph bounds
  if (settings.watermark?.enabled) {
    await renderArtisticWatermark(ctx, L, photo, settings);
  }

  // 5.8 Full-Bleed Frosted Glass Overlay Pill (overlay-glass mode)
  if (settings.frameStyle === 'overlay-glass' && L.glassCardRect && hasAnyFooterContent) {
    const g = L.glassCardRect;
    ctx.save();
    // Clip to rounded pill and draw real blurred underlying photo strip!
    roundedRectPath(ctx, g.x, g.y, g.w, g.h, g.r);
    ctx.clip();

    const blurStrip = document.createElement('canvas');
    const bw = 220;
    const bh = Math.max(24, Math.round((g.h / g.w) * bw));
    blurStrip.width = bw;
    blurStrip.height = bh;
    const bctx = blurStrip.getContext('2d');
    if (bctx) {
      bctx.filter = 'blur(12px) saturate(1.25) brightness(0.75)';
      bctx.drawImage(photo.image, g.x, g.y, g.w, g.h, -12, -12, bw + 24, bh + 24);
      ctx.drawImage(blurStrip, g.x, g.y, g.w, g.h);
    }

    // Translucent dark-smoke frost layer for effortless readability over any photo
    ctx.fillStyle = 'rgba(14, 16, 22, 0.48)';
    ctx.fillRect(g.x, g.y, g.w, g.h);
    ctx.restore();

    // Crisp specular glass rim stroke
    ctx.save();
    roundedRectPath(ctx, g.x, g.y, g.w, g.h, g.r);
    ctx.strokeStyle = 'rgba(255, 255, 255, 0.28)';
    ctx.lineWidth = Math.max(1.2, L.innerStrokeWidth * 1.2);
    ctx.stroke();
    ctx.restore();
  }

  // 6. Inner Hairline Stroke
  if (settings.innerStroke) {
    ctx.save();
    ctx.strokeStyle = colors.strokeColor;
    ctx.lineWidth = L.innerStrokeWidth;
    const inset = L.innerStrokeWidth / 2;
    if (L.photoRadiusPx > 0) {
      roundedRectPath(
        ctx,
        L.photoX + inset,
        L.photoY + inset,
        L.photoWidth - L.innerStrokeWidth,
        L.photoHeight - L.innerStrokeWidth,
        L.photoRadiusPx
      );
      ctx.stroke();
    } else {
      ctx.strokeRect(
        L.photoX + inset,
        L.photoY + inset,
        L.photoWidth - L.innerStrokeWidth,
        L.photoHeight - L.innerStrokeWidth
      );
    }
    ctx.restore();
  }

  // 7. Editorial Keylines / Viewfinder Marks / Film Rebate Accents
  drawDecorations(ctx, L, settings, colors);
  if (settings.frameStyle === 'film-rebate') {
    drawFilmRebateAccents(ctx, L, photo, colors);
  }

  // 8. Render Typography, Palette Swatches & Authentic Brand Logo
  const fonts = getFontFamilies(settings.fontTheme);
  const baseUnit = L.opticalUnit;
  const fontScale = settings.fontScale;

  const primarySize = Math.round(baseUnit * 0.25 * fontScale);
  const secondarySize = Math.round(baseUnit * 0.18 * fontScale);

  const fitFontScale = (
    text: string,
    fontSpec: (sz: number) => string,
    baseSize: number,
    trackingEm: number,
    maxWidth: number
  ) => {
    if (!text || maxWidth <= 20) return baseSize;
    ctx.font = fontSpec(baseSize);
    const w = measureTrackedText(ctx, text, baseSize * trackingEm);
    if (w <= maxWidth) return baseSize;
    return Math.max(baseSize * 0.62, (baseSize * maxWidth) / w);
  };

  const drawLogoAt = (
    x: number,
    yCenter: number,
    containerH: number,
    align: 'left' | 'center' | 'right',
    heightScaleBoost = 1.0
  ) => {
    if (!logoObj) return 0;
    const drawH = containerH * logoObj.visualHeightFactor * heightScaleBoost * settings.logoScale;
    const drawW = drawH * logoObj.aspectRatio;
    let drawX = x;
    if (align === 'center') drawX = x - drawW / 2;
    else if (align === 'right') drawX = x - drawW;
    ctx.drawImage(logoObj.img, drawX, yCenter - drawH / 2, drawW, drawH);
    return drawW;
  };

  if (hasAnyFooterContent && L.isSideSpine && L.spineWidth > 0) {
    // === ORIENTAL / GALLERY RIGHT SIDE SPINE (Vertical Art Margin) ===
    const spineCenterX = L.spineX + L.spineWidth * 0.54;
    ctx.save();
    ctx.textBaseline = 'middle';

    // Top: Brand Logo centered horizontally in spine
    let topCursorY = L.spineY + Math.round(L.spineWidth * 0.12);
    if (logoObj) {
      const maxLogoW = L.spineWidth * 0.62 * settings.logoScale;
      const maxLogoH = L.spineWidth * 0.42 * settings.logoScale;
      let drawH = maxLogoH;
      let drawW = drawH * logoObj.aspectRatio;
      if (drawW > maxLogoW) {
        drawW = maxLogoW;
        drawH = drawW / logoObj.aspectRatio;
      }
      ctx.drawImage(logoObj.img, spineCenterX - drawW / 2, topCursorY, drawW, drawH);
      topCursorY += drawH + Math.round(L.spineWidth * 0.24);
    }

    // Vertical hairline accent rule
    const ruleLen = Math.round(L.spineHeight * 0.08);
    ctx.fillStyle = colors.ruleColor;
    ctx.fillRect(spineCenterX - 0.5, topCursorY, Math.max(1, L.innerStrokeWidth), ruleLen);
    topCursorY += ruleLen + Math.round(L.spineWidth * 0.24);

    // Rotated vertical editorial typography (top-to-bottom reading)
    const verticalMain = [textData.titleLine, textData.cameraLine].filter(Boolean).join('  —  ');
    const verticalSub = [textData.specsLine, textData.lensLine, textData.dateLine, textData.subtitleLine]
      .filter(Boolean)
      .join('  ·  ');

    const bottomReserve = settings.showPaletteDots ? L.spineWidth * 1.45 : L.spineWidth * 0.3;
    const availVerticalLen = Math.max(80, L.spineY + L.spineHeight - topCursorY - bottomReserve);

    ctx.save();
    ctx.translate(spineCenterX, topCursorY);
    ctx.rotate(Math.PI / 2);

    if (verticalMain && verticalSub) {
      const pSz = fitFontScale(
        verticalMain,
        (s) => `600 ${s}px ${fonts.primary}`,
        primarySize * 0.96,
        settings.letterSpacing + 0.04,
        availVerticalLen
      );
      const sSz = fitFontScale(
        verticalSub,
        (s) => `400 ${s}px ${fonts.specs}`,
        secondarySize * 0.92,
        settings.letterSpacing + 0.04,
        availVerticalLen
      );
      const laneOffset = Math.round(baseUnit * 0.16 * fontScale);
      ctx.fillStyle = colors.textColor;
      ctx.font = `600 ${pSz}px ${fonts.primary}`;
      drawTrackedText(ctx, verticalMain, 0, -laneOffset, pSz * (settings.letterSpacing + 0.04), 'left');

      ctx.fillStyle = colors.mutedTextColor;
      ctx.font = `400 ${sSz}px ${fonts.specs}`;
      drawTrackedText(ctx, verticalSub, 0, laneOffset, sSz * (settings.letterSpacing + 0.04), 'left');
    } else if (verticalMain || verticalSub) {
      const single = verticalMain || verticalSub;
      const pSz = fitFontScale(
        single,
        (s) => `500 ${s}px ${fonts.primary}`,
        primarySize * 0.96,
        settings.letterSpacing + 0.04,
        availVerticalLen
      );
      ctx.fillStyle = colors.textColor;
      ctx.font = `500 ${pSz}px ${fonts.primary}`;
      drawTrackedText(ctx, single, 0, 0, pSz * (settings.letterSpacing + 0.04), 'left');
    }
    ctx.restore();

    // Bottom of spine: vertical stack of 5 extracted palette color dots!
    if (settings.showPaletteDots && photo.toneProfile.paletteSwatches.length > 0) {
      const swatches = photo.toneProfile.paletteSwatches;
      const dotR = Math.max(4, Math.round(L.spineWidth * 0.068));
      const dotGap = dotR * 1.3;
      const totalH = swatches.length * dotR * 2 + (swatches.length - 1) * dotGap;
      const startY = L.spineY + L.spineHeight - totalH;
      for (let i = 0; i < swatches.length; i++) {
        const cy = startY + dotR + i * (dotR * 2 + dotGap);
        ctx.beginPath();
        ctx.arc(spineCenterX, cy, dotR, 0, Math.PI * 2);
        ctx.fillStyle = swatches[i];
        ctx.fill();
        ctx.strokeStyle = colors.isDarkBg ? 'rgba(255,255,255,0.22)' : 'rgba(0,0,0,0.14)';
        ctx.lineWidth = Math.max(1, dotR * 0.14);
        ctx.stroke();
      }
    }

    ctx.restore();
  } else if (hasAnyFooterContent && L.footerHeight > 0) {
    const centerY = L.footerY + L.footerHeight * (settings.decoration === 'footer-rule' ? 0.55 : 0.5);
    ctx.textBaseline = 'middle';

    if (L.effectiveComposition === 'palette-card') {
      // === CHROMATIC PALETTE CARD: Left (5 Extracted Swatches + Camera/Title) | Right (Logo + Specs) ===
      const dotR = Math.max(5, Math.round(baseUnit * 0.088));
      const swatches = photo.toneProfile.paletteSwatches;

      // Top/Left: Color Swatch row + Subtitle/Specs balanced cleanly
      const leftPrimary = textData.cameraLine || textData.titleLine;
      const rightPrimary = textData.specsLine;
      const rightSub = [textData.lensLine, textData.dateLine, textData.subtitleLine]
        .filter(Boolean)
        .join('  ·  ');

      const offset = Math.round(baseUnit * 0.165 * fontScale);

      // Left column: Top = 5 Color Dots, Bottom = Camera/Title
      if (swatches.length > 0) {
        drawPaletteSwatches(
          ctx,
          swatches,
          L.footerX,
          leftPrimary ? centerY - offset : centerY,
          dotR,
          'left',
          colors.isDarkBg
        );
      }
      if (leftPrimary) {
        const maxLeftW = L.footerWidth * 0.46;
        const pSize = fitFontScale(
          leftPrimary,
          (sz) => `600 ${sz}px ${fonts.primary}`,
          primarySize * 0.94,
          settings.letterSpacing,
          maxLeftW
        );
        ctx.fillStyle = colors.textColor;
        ctx.font = `600 ${pSize}px ${fonts.primary}`;
        drawTrackedText(
          ctx,
          leftPrimary,
          L.footerX,
          swatches.length > 0 ? centerY + offset : centerY,
          pSize * settings.letterSpacing,
          'left'
        );
      }

      // Right column: Logo at far right + Specs next to it
      let rightCursorX = L.footerX + L.footerWidth;
      if (logoObj) {
        const logoW = drawLogoAt(rightCursorX, centerY, L.footerHeight, 'right', 0.96);
        rightCursorX -= logoW + Math.round(baseUnit * 0.22);
      }

      const maxRightW = L.footerWidth * 0.46;
      if (rightPrimary && rightSub) {
        const pSize = fitFontScale(
          rightPrimary,
          (sz) => `600 ${sz}px ${fonts.specs}`,
          primarySize * 0.92,
          settings.letterSpacing + 0.01,
          maxRightW
        );
        const sSize = fitFontScale(
          rightSub,
          (sz) => `400 ${sz}px ${fonts.secondary}`,
          secondarySize * 0.95,
          settings.letterSpacing + 0.02,
          maxRightW
        );
        ctx.fillStyle = colors.textColor;
        ctx.font = `600 ${pSize}px ${fonts.specs}`;
        drawTrackedText(ctx, rightPrimary, rightCursorX, centerY - offset, pSize * (settings.letterSpacing + 0.01), 'right');
        ctx.fillStyle = colors.mutedTextColor;
        ctx.font = `400 ${sSize}px ${fonts.secondary}`;
        drawTrackedText(ctx, rightSub, rightCursorX, centerY + offset, sSize * (settings.letterSpacing + 0.02), 'right');
      } else if (rightPrimary || rightSub) {
        const single = rightPrimary || rightSub;
        const pSize = fitFontScale(
          single,
          (sz) => `500 ${sz}px ${fonts.specs}`,
          primarySize * 0.94,
          settings.letterSpacing,
          maxRightW
        );
        ctx.fillStyle = colors.textColor;
        ctx.font = `500 ${pSize}px ${fonts.specs}`;
        drawTrackedText(ctx, single, rightCursorX, centerY, pSize * settings.letterSpacing, 'right');
      }
    } else if (L.effectiveComposition === 'split') {
      // === CLASSIC SPLIT ===
      const leftPrimary = textData.cameraLine || textData.titleLine;
      const leftSecondary = textData.cameraLine
        ? [textData.lensLine, textData.titleLine].filter(Boolean).join('  ·  ')
        : textData.lensLine;

      const rightPrimary = textData.specsLine;
      const rightSecondary = [textData.dateLine, textData.subtitleLine].filter(Boolean).join('  ·  ');

      const hasLeftText = Boolean(leftPrimary || leftSecondary);
      const hasRightText = Boolean(rightPrimary || rightSecondary);

      let leftCursorX = L.footerX;

      if (settings.accentBar) {
        const barW = Math.max(3, Math.round(baseUnit * 0.032));
        const barH = Math.round(L.footerHeight * 0.42);
        ctx.fillStyle = colors.accentColor;
        ctx.fillRect(leftCursorX, centerY - barH / 2, barW, barH);
        leftCursorX += barW + Math.round(baseUnit * 0.14);
      }

      if (logoObj) {
        const logoW = drawLogoAt(leftCursorX, centerY, L.footerHeight, 'left');
        leftCursorX += logoW;

        if (hasLeftText) {
          const gap = Math.round(baseUnit * 0.24);
          ctx.fillStyle = colors.ruleColor;
          const divH = Math.round(L.footerHeight * 0.36);
          ctx.fillRect(
            leftCursorX + gap * 0.5,
            centerY - divH / 2,
            Math.max(1, Math.round(baseUnit * 0.011)),
            divH
          );
          leftCursorX += gap;
        }
      }

      const maxLeftW = hasRightText
        ? Math.max(80, L.footerWidth * 0.52 - (leftCursorX - L.footerX))
        : L.footerWidth - (leftCursorX - L.footerX);

      if (leftPrimary && leftSecondary) {
        const pSize = fitFontScale(leftPrimary, (sz) => `600 ${sz}px ${fonts.primary}`, primarySize, settings.letterSpacing, maxLeftW);
        const sSize = fitFontScale(leftSecondary, (sz) => `400 ${sz}px ${fonts.secondary}`, secondarySize, settings.letterSpacing + 0.01, maxLeftW);
        const offset = Math.round(baseUnit * 0.155 * fontScale);
        ctx.fillStyle = colors.textColor;
        ctx.font = `600 ${pSize}px ${fonts.primary}`;
        drawTrackedText(ctx, leftPrimary, leftCursorX, centerY - offset, pSize * settings.letterSpacing, 'left');

        ctx.fillStyle = colors.mutedTextColor;
        ctx.font = `400 ${sSize}px ${fonts.secondary}`;
        drawTrackedText(ctx, leftSecondary, leftCursorX, centerY + offset, sSize * (settings.letterSpacing + 0.01), 'left');
      } else if (leftPrimary || leftSecondary) {
        const single = leftPrimary || leftSecondary;
        const pSize = fitFontScale(single, (sz) => `600 ${sz}px ${fonts.primary}`, primarySize, settings.letterSpacing, maxLeftW);
        ctx.fillStyle = colors.textColor;
        ctx.font = `600 ${pSize}px ${fonts.primary}`;
        drawTrackedText(ctx, single, leftCursorX, centerY, pSize * settings.letterSpacing, 'left');
      }

      // Optional centered palette dots when enabled on split layout (only if wide enough)
      if (settings.showPaletteDots && photo.toneProfile.paletteSwatches.length > 0 && L.footerWidth > 720) {
        const dotR = Math.max(3.5, Math.round(baseUnit * 0.062));
        drawPaletteSwatches(ctx, photo.toneProfile.paletteSwatches, L.footerX + L.footerWidth * 0.5, centerY, dotR, 'center', colors.isDarkBg);
      }

      const rightEdgeX = L.footerX + L.footerWidth;
      const maxRightW = L.footerWidth * 0.46;
      if (rightPrimary && rightSecondary) {
        const pSize = fitFontScale(rightPrimary, (sz) => `600 ${sz}px ${fonts.specs}`, Math.round(primarySize * 0.94), settings.letterSpacing + 0.01, maxRightW);
        const sSize = fitFontScale(rightSecondary, (sz) => `400 ${sz}px ${fonts.secondary}`, secondarySize, settings.letterSpacing + 0.02, maxRightW);
        const offset = Math.round(baseUnit * 0.155 * fontScale);
        ctx.fillStyle = colors.textColor;
        ctx.font = `600 ${pSize}px ${fonts.specs}`;
        drawTrackedText(ctx, rightPrimary, rightEdgeX, centerY - offset, pSize * (settings.letterSpacing + 0.01), 'right');

        ctx.fillStyle = colors.mutedTextColor;
        ctx.font = `400 ${sSize}px ${fonts.secondary}`;
        drawTrackedText(ctx, rightSecondary, rightEdgeX, centerY + offset, sSize * (settings.letterSpacing + 0.02), 'right');
      } else if (rightPrimary || rightSecondary) {
        const single = rightPrimary || rightSecondary;
        const pSize = fitFontScale(single, (sz) => `600 ${sz}px ${fonts.specs}`, Math.round(primarySize * 0.96), settings.letterSpacing + 0.01, maxRightW);
        ctx.fillStyle = colors.textColor;
        ctx.font = `600 ${pSize}px ${fonts.specs}`;
        drawTrackedText(ctx, single, rightEdgeX, centerY, pSize * (settings.letterSpacing + 0.01), 'right');
      }
    } else if (L.effectiveComposition === 'centered') {
      // === CENTERED GALLERY ===
      const cx = L.footerX + L.footerWidth / 2;
      const topParts = [textData.titleLine, textData.cameraLine].filter(Boolean);
      const topLine = topParts.join('  —  ');
      const bottomParts = [
        textData.specsLine,
        textData.lensLine && !topLine ? textData.lensLine : '',
        textData.dateLine,
        textData.subtitleLine,
      ].filter(Boolean);
      const bottomLine = bottomParts.join('  ·  ');

      const hasLogo = Boolean(logoObj);
      const maxW = L.footerWidth * 0.92;

      if (hasLogo && (topLine || bottomLine)) {
        const row1Y = centerY - L.footerHeight * 0.18;
        const row2Y = centerY + L.footerHeight * 0.2;

        if (topLine && !bottomLine) {
          drawLogoAt(cx, row1Y, L.footerHeight, 'center', 0.8);
          const pSize = fitFontScale(topLine, (sz) => `500 ${sz}px ${fonts.primary}`, primarySize * 0.92, settings.letterSpacing, maxW);
          ctx.fillStyle = colors.textColor;
          ctx.font = `500 ${pSize}px ${fonts.primary}`;
          drawTrackedText(ctx, topLine, cx, row2Y, pSize * settings.letterSpacing, 'center');
        } else {
          const pSize = fitFontScale(topLine, (sz) => `600 ${sz}px ${fonts.primary}`, primarySize * 0.9, settings.letterSpacing, maxW * 0.72);
          ctx.font = `600 ${pSize}px ${fonts.primary}`;
          const textW = topLine ? measureTrackedText(ctx, topLine, pSize * settings.letterSpacing) : 0;
          const logoDrawH = L.footerHeight * logoObj!.visualHeightFactor * 0.82 * settings.logoScale;
          const logoDrawW = logoDrawH * logoObj!.aspectRatio;
          const gap = topLine ? Math.round(baseUnit * 0.2) : 0;
          const groupW = logoDrawW + gap + textW;
          const startX = cx - groupW / 2;

          ctx.drawImage(logoObj!.img, startX, row1Y - logoDrawH / 2, logoDrawW, logoDrawH);
          if (topLine) {
            ctx.fillStyle = colors.textColor;
            drawTrackedText(ctx, topLine, startX + logoDrawW + gap, row1Y, pSize * settings.letterSpacing, 'left');
          }

          if (bottomLine) {
            const sSize = fitFontScale(bottomLine, (sz) => `400 ${sz}px ${fonts.specs}`, secondarySize * 0.96, settings.letterSpacing + 0.02, maxW);
            ctx.fillStyle = colors.mutedTextColor;
            ctx.font = `400 ${sSize}px ${fonts.specs}`;
            drawTrackedText(ctx, bottomLine, cx, row2Y, sSize * (settings.letterSpacing + 0.02), 'center');
          }
        }
      } else if (hasLogo) {
        drawLogoAt(cx, centerY, L.footerHeight, 'center');
      } else if (topLine && bottomLine) {
        const offset = Math.round(baseUnit * 0.16 * fontScale);
        const pSize = fitFontScale(topLine, (sz) => `600 ${sz}px ${fonts.primary}`, primarySize, settings.letterSpacing, maxW);
        ctx.fillStyle = colors.textColor;
        ctx.font = `600 ${pSize}px ${fonts.primary}`;
        drawTrackedText(ctx, topLine, cx, centerY - offset, pSize * settings.letterSpacing, 'center');

        const sSize = fitFontScale(bottomLine, (sz) => `400 ${sz}px ${fonts.specs}`, secondarySize, settings.letterSpacing + 0.02, maxW);
        ctx.fillStyle = colors.mutedTextColor;
        ctx.font = `400 ${sSize}px ${fonts.specs}`;
        drawTrackedText(ctx, bottomLine, cx, centerY + offset, sSize * (settings.letterSpacing + 0.02), 'center');
      } else {
        const single = topLine || bottomLine;
        const pSize = fitFontScale(single, (sz) => `500 ${sz}px ${fonts.primary}`, primarySize, settings.letterSpacing, maxW);
        ctx.fillStyle = colors.textColor;
        ctx.font = `500 ${pSize}px ${fonts.primary}`;
        drawTrackedText(ctx, single, cx, centerY, pSize * settings.letterSpacing, 'center');
      }

      if (settings.showPaletteDots && photo.toneProfile.paletteSwatches.length > 0) {
        const dotR = Math.max(3.5, Math.round(baseUnit * 0.056));
        drawPaletteSwatches(ctx, photo.toneProfile.paletteSwatches, L.footerX + L.footerWidth, centerY, dotR, 'right', colors.isDarkBg);
      }
    } else if (L.effectiveComposition === 'minimal-line') {
      // === MINIMAL SINGLE-LINE ===
      let leftCursor = L.footerX;
      if (logoObj) {
        const logoW = drawLogoAt(leftCursor, centerY, L.footerHeight, 'left', 0.94);
        leftCursor += logoW + Math.round(baseUnit * 0.22);
      }

      const leftText = [textData.titleLine, textData.cameraLine, textData.lensLine]
        .filter(Boolean)
        .join('  ·  ');
      const rightText = [textData.specsLine, textData.dateLine, textData.subtitleLine]
        .filter(Boolean)
        .join('  ·  ');

      if (leftText) {
        const maxLeft = rightText
          ? L.footerWidth * 0.5 - (leftCursor - L.footerX)
          : L.footerWidth - (leftCursor - L.footerX);
        const sz = fitFontScale(
          leftText,
          (s) => `500 ${s}px ${fonts.primary}`,
          secondarySize * 1.08,
          settings.letterSpacing + 0.02,
          maxLeft
        );
        ctx.fillStyle = colors.textColor;
        ctx.font = `500 ${sz}px ${fonts.primary}`;
        drawTrackedText(ctx, leftText, leftCursor, centerY, sz * (settings.letterSpacing + 0.02), 'left');
      }

      let rightEdge = L.footerX + L.footerWidth;
      if (settings.showPaletteDots && photo.toneProfile.paletteSwatches.length > 0) {
        const dotR = Math.max(3.5, Math.round(baseUnit * 0.062));
        const swW = drawPaletteSwatches(ctx, photo.toneProfile.paletteSwatches, rightEdge, centerY, dotR, 'right', colors.isDarkBg);
        rightEdge -= swW + Math.round(baseUnit * 0.2);
      }

      if (rightText) {
        const maxRight = Math.max(80, rightEdge - (L.footerX + L.footerWidth * 0.48));
        const sz = fitFontScale(
          rightText,
          (s) => `400 ${s}px ${fonts.specs}`,
          secondarySize * 1.04,
          settings.letterSpacing + 0.03,
          maxRight
        );
        ctx.fillStyle = colors.mutedTextColor;
        ctx.font = `400 ${sz}px ${fonts.specs}`;
        drawTrackedText(ctx, rightText, rightEdge, centerY, sz * (settings.letterSpacing + 0.03), 'right');
      }
    } else {
      // === EDITORIAL SIGNATURE ===
      const leftMain = textData.titleLine || textData.cameraLine;
      const leftSub = textData.titleLine
        ? [textData.subtitleLine, textData.dateLine].filter(Boolean).join('  ·  ')
        : [textData.lensLine, textData.dateLine].filter(Boolean).join('  ·  ');

      const rightMain = textData.titleLine ? textData.cameraLine || textData.specsLine : textData.specsLine;
      const rightSub = textData.titleLine ? textData.specsLine : textData.subtitleLine;

      const maxLeftW = L.footerWidth * 0.46;
      const offset = Math.round(baseUnit * 0.16 * fontScale);

      if (leftMain && leftSub) {
        const pSize = fitFontScale(leftMain, (s) => `600 ${s}px ${fonts.primary}`, primarySize * 1.08, settings.letterSpacing, maxLeftW);
        ctx.fillStyle = colors.textColor;
        ctx.font = `600 ${pSize}px ${fonts.primary}`;
        drawTrackedText(ctx, leftMain, L.footerX, centerY - offset, pSize * settings.letterSpacing, 'left');

        const sSize = fitFontScale(leftSub, (s) => `400 ${s}px ${fonts.secondary}`, secondarySize, settings.letterSpacing + 0.02, maxLeftW);
        ctx.fillStyle = colors.mutedTextColor;
        ctx.font = `400 ${sSize}px ${fonts.secondary}`;
        drawTrackedText(ctx, leftSub, L.footerX, centerY + offset, sSize * (settings.letterSpacing + 0.02), 'left');
      } else if (leftMain) {
        const pSize = fitFontScale(leftMain, (s) => `600 ${s}px ${fonts.primary}`, primarySize * 1.08, settings.letterSpacing, maxLeftW);
        ctx.fillStyle = colors.textColor;
        ctx.font = `600 ${pSize}px ${fonts.primary}`;
        drawTrackedText(ctx, leftMain, L.footerX, centerY, pSize * settings.letterSpacing, 'left');
      }

      let rightCursorX = L.footerX + L.footerWidth;
      if (logoObj) {
        const logoW = drawLogoAt(rightCursorX, centerY, L.footerHeight, 'right', 0.92);
        rightCursorX -= logoW + Math.round(baseUnit * 0.22);
      }

      const maxRightW = L.footerWidth * 0.44;
      if (rightMain && rightSub) {
        const pSize = fitFontScale(rightMain, (s) => `500 ${s}px ${fonts.specs}`, primarySize * 0.9, settings.letterSpacing, maxRightW);
        ctx.fillStyle = colors.textColor;
        ctx.font = `500 ${pSize}px ${fonts.specs}`;
        drawTrackedText(ctx, rightMain, rightCursorX, centerY - offset, pSize * settings.letterSpacing, 'right');

        const sSize = fitFontScale(rightSub, (s) => `400 ${s}px ${fonts.specs}`, secondarySize * 0.96, settings.letterSpacing + 0.02, maxRightW);
        ctx.fillStyle = colors.mutedTextColor;
        ctx.font = `400 ${sSize}px ${fonts.specs}`;
        drawTrackedText(ctx, rightSub, rightCursorX, centerY + offset, sSize * (settings.letterSpacing + 0.02), 'right');
      } else if (rightMain || rightSub) {
        const single = rightMain || rightSub;
        const pSize = fitFontScale(single, (s) => `500 ${s}px ${fonts.specs}`, primarySize * 0.9, settings.letterSpacing, maxRightW);
        ctx.fillStyle = colors.textColor;
        ctx.font = `500 ${pSize}px ${fonts.specs}`;
        drawTrackedText(ctx, single, rightCursorX, centerY, pSize * settings.letterSpacing, 'right');
      }

      if (settings.showPaletteDots && photo.toneProfile.paletteSwatches.length > 0 && L.footerWidth > 720) {
        const dotR = Math.max(3.5, Math.round(baseUnit * 0.06));
        drawPaletteSwatches(ctx, photo.toneProfile.paletteSwatches, L.footerX + L.footerWidth * 0.5, centerY, dotR, 'center', colors.isDarkBg);
      }
    }
  }

  ctx.restore();

  return {
    layout: fullLayout,
    canvasWidth: cw,
    canvasHeight: ch,
  };
}
