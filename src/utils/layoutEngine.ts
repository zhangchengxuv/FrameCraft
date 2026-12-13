import type {
  AspectBucket,
  BorderDensity,
  FrameSettings,
  ImageToneProfile,
  LayoutComposition,
  TargetAspectRatio,
} from '../types/frame';

export interface ResolvedColors {
  bgColor: string;
  textColor: string;
  mutedTextColor: string;
  accentColor: string;
  isDarkBg: boolean;
  strokeColor: string;
  ruleColor: string;
}

export interface ComputedLayout {
  canvasWidth: number;
  canvasHeight: number;
  photoX: number;
  photoY: number;
  photoWidth: number;
  photoHeight: number;
  marginTop: number;
  marginLeft: number;
  marginRight: number;
  marginBottom: number;
  footerX: number;
  footerY: number;
  footerWidth: number;
  footerHeight: number;
  /** Physical outer gallery frame molding thickness (for gallery-frame) */
  outerFrameWidth: number;
  /** Frosted glass inner card bounding box (for glass-card & overlay-glass) */
  glassCardRect?: { x: number; y: number; w: number; h: number; r: number };
  /** Editorial top header strip (for magazine-cover) */
  headerBar?: { x: number; y: number; w: number; h: number };
  /** When true, metadata is rendered vertically in the right gallery spine */
  isSideSpine: boolean;
  spineX: number;
  spineY: number;
  spineWidth: number;
  spineHeight: number;
  effectiveComposition: LayoutComposition;
  adaptationNote: string | null;
  opticalUnit: number;
  photoRadiusPx: number;
  innerStrokeWidth: number;
}

const DENSITY_MARGIN_RATIO: Record<BorderDensity, number> = {
  minimal: 0.028,
  balanced: 0.052,
  gallery: 0.088,
  exhibition: 0.132,
};

const TARGET_ASPECT_VALUES: Record<Exclude<TargetAspectRatio, 'original'>, number> = {
  '4:5': 4 / 5,
  '3:4': 3 / 4,
  '1:1': 1,
  '16:9': 16 / 9,
};

export function hexLuminance(hex: string): number {
  const clean = hex.replace('#', '');
  if (clean.length !== 6) return 240;
  const r = parseInt(clean.slice(0, 2), 16);
  const g = parseInt(clean.slice(2, 4), 16);
  const b = parseInt(clean.slice(4, 6), 16);
  return 0.2126 * r + 0.7152 * g + 0.0722 * b;
}

export function resolveFrameColors(
  settings: FrameSettings,
  tone: ImageToneProfile
): ResolvedColors {
  if (settings.frameStyle === 'ambient-blur' || settings.frameStyle === 'glass-card') {
    const dark = settings.blurBrightness < 0.88;
    return {
      bgColor: settings.bgColor,
      textColor: dark ? '#F8FAFC' : '#14161B',
      mutedTextColor: dark ? 'rgba(248, 250, 252, 0.75)' : 'rgba(20, 22, 27, 0.66)',
      accentColor: settings.accentColor,
      isDarkBg: dark,
      strokeColor: dark ? 'rgba(255,255,255,0.18)' : 'rgba(0,0,0,0.08)',
      ruleColor: dark ? 'rgba(255,255,255,0.22)' : 'rgba(0,0,0,0.14)',
    };
  }

  if (settings.frameStyle === 'overlay-glass') {
    return {
      bgColor: '#121318',
      textColor: '#F8FAFC',
      mutedTextColor: 'rgba(248, 250, 252, 0.76)',
      accentColor: settings.accentColor,
      isDarkBg: true,
      strokeColor: 'rgba(255,255,255,0.22)',
      ruleColor: 'rgba(255,255,255,0.22)',
    };
  }

  let bgColor = settings.bgColor;
  let textColor = settings.textColor;
  let mutedTextColor = settings.mutedTextColor;

  if (settings.bgMode === 'auto-luminance') {
    const preferDark = tone.edgeLuminance < 95 || tone.avgLuminance < 84;
    if (preferDark) {
      bgColor = '#101114';
      textColor = '#EAECEF';
      mutedTextColor = '#8A8F9B';
    } else {
      bgColor = '#F8F7F4';
      textColor = '#17191E';
      mutedTextColor = '#707580';
    }
  } else if (settings.bgMode === 'auto-tint') {
    const preferDark = tone.edgeLuminance < 88 || tone.avgLuminance < 80;
    if (preferDark) {
      bgColor = tone.harmonizedTintDark;
      textColor = '#ECEEF2';
      mutedTextColor = 'rgba(236, 238, 242, 0.64)';
    } else {
      bgColor = tone.harmonizedTintLight;
      textColor = '#1A1D23';
      mutedTextColor = 'rgba(26, 29, 35, 0.58)';
    }
  } else if (settings.bgMode === 'custom') {
    const lum = hexLuminance(bgColor);
    const isDark = lum < 128;
    textColor = isDark ? '#F1F2F6' : '#16181D';
    mutedTextColor = isDark ? 'rgba(241, 242, 246, 0.62)' : 'rgba(22, 24, 29, 0.56)';
  }

  const isDarkBg = hexLuminance(bgColor) < 128;
  const strokeColor = isDarkBg ? 'rgba(255, 255, 255, 0.12)' : 'rgba(0, 0, 0, 0.085)';
  const ruleColor = isDarkBg ? 'rgba(255, 255, 255, 0.16)' : 'rgba(24, 24, 27, 0.13)';

  return {
    bgColor,
    textColor,
    mutedTextColor,
    accentColor: settings.accentColor,
    isDarkBg,
    strokeColor,
    ruleColor,
  };
}

/**
 * Optical Harmonic & Aspect-Adaptive Layout Calculator.
 * Supports 13 distinct artistic frame geometries with seamless multi-aspect adaptation.
 */
export function computeFrameLayout(
  photoW: number,
  photoH: number,
  aspectBucket: AspectBucket,
  settings: FrameSettings,
  hasAnyFooterContent: boolean
): ComputedLayout {
  const geoMean = Math.sqrt(photoW * photoH);
  const shortEdge = Math.min(photoW, photoH);

  // Pure Watermark Mode (No Border): exact original photo canvas!
  if (!settings.frameEnabled) {
    return {
      canvasWidth: photoW,
      canvasHeight: photoH,
      photoX: 0,
      photoY: 0,
      photoWidth: photoW,
      photoHeight: photoH,
      marginTop: 0,
      marginLeft: 0,
      marginRight: 0,
      marginBottom: 0,
      footerX: 0,
      footerY: photoH,
      footerWidth: photoW,
      footerHeight: 0,
      outerFrameWidth: 0,
      isSideSpine: false,
      spineX: photoW,
      spineY: 0,
      spineWidth: 0,
      spineHeight: photoH,
      effectiveComposition: settings.composition,
      adaptationNote: '纯水印模式：保持 100% 原图像素尺寸与画幅比例',
      opticalUnit: Math.min(geoMean * 0.09, photoW * 0.145),
      photoRadiusPx: 0,
      innerStrokeWidth: 1,
    };
  }

  let sideFactor = 1.0;
  let topFactor = 1.0;
  let footerFactor = 1.0;
  let effectiveComposition: LayoutComposition = settings.composition;
  let adaptationNote: string | null = null;

  let isSideSpine = settings.frameStyle === 'gallery-side';
  if (isSideSpine && settings.autoAdaptAspect && aspectBucket === 'tall') {
    isSideSpine = false;
    effectiveComposition = 'centered';
    adaptationNote = '修长竖屏自适应：侧栏自动转为底部居中排版，保持纵向呼吸感';
  }

  if (settings.autoAdaptAspect && !adaptationNote) {
    switch (aspectBucket) {
      case 'panoramic': {
        sideFactor =
          settings.frameStyle === 'museum-mat' || settings.frameStyle === 'gallery-frame'
            ? 0.68
            : 0.44;
        topFactor = 0.86;
        footerFactor = 0.78;
        if (effectiveComposition === 'centered') {
          effectiveComposition = 'minimal-line';
          adaptationNote = '宽银幕自适应：收敛左右留白并切换单行片尾排版';
        } else {
          adaptationNote = '宽银幕自适应：收敛左右留白并压低底栏高度';
        }
        break;
      }
      case 'landscape':
        break;
      case 'square':
        sideFactor = 1.04;
        topFactor = 1.04;
        footerFactor = 0.96;
        adaptationNote = '方画幅自适应：均衡四边视觉留白';
        break;
      case 'portrait':
        sideFactor = 0.84;
        topFactor = 0.92;
        footerFactor = 0.94;
        adaptationNote = '竖构图自适应：收窄左右边距并优化横向呼吸间距';
        break;
      case 'tall':
        sideFactor = 0.56;
        topFactor = 0.76;
        footerFactor = 0.88;
        if (effectiveComposition === 'split' || effectiveComposition === 'editorial') {
          effectiveComposition = 'centered';
          adaptationNote = '修长竖屏自适应：收窄侧边并自动切换居中双行，杜绝参数拥挤';
        } else {
          adaptationNote = '修长竖屏自适应：已收窄侧边距并优化底栏比例';
        }
        break;
    }
  }

  const baseMarginRatio = DENSITY_MARGIN_RATIO[settings.density] * settings.borderScale;
  const baseMarginPx = geoMean * baseMarginRatio;

  const rawFooterBase =
    Math.min(geoMean * 0.105, Math.max(shortEdge * 0.132, geoMean * 0.082)) *
    settings.footerScale *
    footerFactor;

  const footerHeight =
    hasAnyFooterContent && !isSideSpine
      ? Math.round(
          rawFooterBase *
            (effectiveComposition === 'minimal-line'
              ? 0.78
              : effectiveComposition === 'centered'
                ? 1.14
                : effectiveComposition === 'palette-card'
                  ? 1.12
                  : 1.0)
        )
      : 0;

  let marginTop = 0;
  let marginLeft = 0;
  let marginRight = 0;
  let marginBottom = 0;
  let spineWidth = 0;
  let outerFrameWidth = 0;
  let headerHeight = 0;

  switch (settings.frameStyle) {
    case 'bottom-bar': {
      marginBottom = hasAnyFooterContent ? 0 : Math.round(baseMarginPx);
      break;
    }

    case 'four-sided': {
      const mSide = Math.round(baseMarginPx * sideFactor);
      const mTop = Math.round(baseMarginPx * topFactor);
      marginLeft = mSide;
      marginRight = mSide;
      marginTop = mTop;
      marginBottom = hasAnyFooterContent
        ? Math.round(mTop * (settings.opticalBottomWeight ? 0.3 : 0.14))
        : Math.round(mTop * (settings.opticalBottomWeight ? 1.25 : 1.0));
      break;
    }

    case 'museum-mat': {
      const matBase = Math.max(baseMarginPx * 1.48, geoMean * 0.082 * settings.borderScale);
      marginLeft = Math.round(matBase * sideFactor);
      marginRight = Math.round(matBase * sideFactor);
      marginTop = Math.round(matBase * topFactor * 0.96);
      marginBottom = hasAnyFooterContent
        ? Math.round(matBase * (settings.opticalBottomWeight ? 0.56 : 0.28))
        : Math.round(matBase * (settings.opticalBottomWeight ? 1.38 : 1.0));
      break;
    }

    case 'gallery-frame': {
      // Physical dark gallery outer frame + wide inner archival cotton mat
      outerFrameWidth = Math.max(12, Math.round(geoMean * 0.022 * settings.borderScale));
      const innerMat = Math.max(baseMarginPx * 1.15, geoMean * 0.068 * settings.borderScale);
      marginLeft = outerFrameWidth + Math.round(innerMat * sideFactor);
      marginRight = outerFrameWidth + Math.round(innerMat * sideFactor);
      marginTop = outerFrameWidth + Math.round(innerMat * topFactor * 0.96);
      marginBottom =
        outerFrameWidth +
        (hasAnyFooterContent
          ? Math.round(innerMat * (settings.opticalBottomWeight ? 0.42 : 0.2))
          : Math.round(innerMat * (settings.opticalBottomWeight ? 1.28 : 1.0)));
      break;
    }

    case 'glass-card': {
      // Blurred outer canvas + inner frosted glass card cradling the photo and footer
      const outerPad = Math.max(baseMarginPx * 1.05, geoMean * 0.056 * settings.borderScale);
      const cardPad = Math.round(geoMean * 0.024 * settings.borderScale);
      marginLeft = Math.round(outerPad * sideFactor) + cardPad;
      marginRight = Math.round(outerPad * sideFactor) + cardPad;
      marginTop = Math.round(outerPad * topFactor) + cardPad;
      marginBottom =
        Math.round(outerPad * topFactor) +
        (hasAnyFooterContent ? Math.round(cardPad * 0.6) : cardPad);
      break;
    }

    case 'ambient-blur': {
      const blurPad = Math.max(baseMarginPx * 1.34, geoMean * 0.07 * settings.borderScale);
      marginLeft = Math.round(blurPad * sideFactor);
      marginRight = Math.round(blurPad * sideFactor);
      marginTop = Math.round(blurPad * topFactor);
      marginBottom = hasAnyFooterContent
        ? Math.round(blurPad * (settings.opticalBottomWeight ? 0.44 : 0.22))
        : Math.round(blurPad * 1.15);
      break;
    }

    case 'magazine-cover': {
      const mSide = Math.round(Math.max(baseMarginPx * 1.05, geoMean * 0.05 * settings.borderScale) * sideFactor);
      headerHeight = Math.round(Math.max(geoMean * 0.052, rawFooterBase * 0.56) * topFactor);
      marginLeft = mSide;
      marginRight = mSide;
      marginTop = Math.round(mSide * 0.55) + headerHeight;
      marginBottom = hasAnyFooterContent ? Math.round(mSide * 0.42) : mSide;
      break;
    }

    case 'cinema-letterbox': {
      const barH = Math.max(footerHeight, Math.round(photoH * 0.13 * settings.borderScale));
      marginTop = barH;
      marginBottom = hasAnyFooterContent ? Math.max(0, Math.round((barH - footerHeight) * 0.5)) : barH;
      break;
    }

    case 'polaroid-print': {
      const sidePad = Math.round(
        Math.max(baseMarginPx * 0.95, geoMean * 0.045 * settings.borderScale) * sideFactor
      );
      marginLeft = sidePad;
      marginRight = sidePad;
      marginTop = Math.round(sidePad * 1.08);
      marginBottom = hasAnyFooterContent
        ? Math.round(sidePad * (settings.opticalBottomWeight ? 0.78 : 0.44))
        : Math.round(sidePad * 2.8);
      break;
    }

    case 'film-rebate': {
      const topRebate = Math.round(Math.max(geoMean * 0.056, baseMarginPx * 0.95) * settings.borderScale);
      const sideRebate = Math.round(Math.max(geoMean * 0.036, baseMarginPx * 0.62) * sideFactor);
      marginTop = topRebate;
      marginLeft = sideRebate;
      marginRight = sideRebate;
      marginBottom = hasAnyFooterContent ? Math.round(topRebate * 0.28) : topRebate;
      break;
    }

    case 'gallery-side': {
      const pad = Math.round(Math.max(baseMarginPx * 1.05, geoMean * 0.055 * settings.borderScale));
      marginTop = Math.round(pad * topFactor);
      marginLeft = Math.round(pad * sideFactor);
      if (isSideSpine) {
        spineWidth = hasAnyFooterContent
          ? Math.round(Math.max(geoMean * 0.115, pad * 1.8) * settings.footerScale)
          : 0;
        marginRight = Math.round(pad * 0.65) + spineWidth;
        marginBottom = Math.round(pad * topFactor);
      } else {
        marginRight = Math.round(pad * sideFactor);
        marginBottom = hasAnyFooterContent ? Math.round(pad * 0.35) : pad;
      }
      break;
    }

    case 'editorial-offset': {
      const base = Math.max(baseMarginPx * 1.28, geoMean * 0.068 * settings.borderScale);
      marginTop = Math.round(base * 1.22 * topFactor);
      marginLeft = Math.round(base * 1.38 * sideFactor);
      marginRight = Math.round(base * 0.78 * sideFactor);
      marginBottom = hasAnyFooterContent
        ? Math.round(base * (settings.opticalBottomWeight ? 0.62 : 0.35))
        : Math.round(base * 1.45);
      break;
    }

    case 'postage-stamp': {
      // Vintage scalloped postage stamp border with breathing shadow margin around the stamp
      const stampPad = Math.round(Math.max(baseMarginPx * 1.35, geoMean * 0.072 * settings.borderScale));
      outerFrameWidth = Math.max(14, Math.round(geoMean * 0.024)); // outer backdrop cushion for scalloped teeth
      marginLeft = outerFrameWidth + Math.round(stampPad * sideFactor);
      marginRight = outerFrameWidth + Math.round(stampPad * sideFactor);
      marginTop = outerFrameWidth + Math.round(stampPad * topFactor * 0.95);
      marginBottom =
        outerFrameWidth +
        (hasAnyFooterContent ? Math.round(stampPad * 0.42) : Math.round(stampPad * 1.1));
      break;
    }

    case 'viewfinder-hud': {
      // Professional EVF camera viewfinder dark housing
      const hudTop = Math.round(Math.max(geoMean * 0.055, baseMarginPx * 0.92) * settings.borderScale);
      const hudSide = Math.round(Math.max(geoMean * 0.038, baseMarginPx * 0.65) * sideFactor);
      marginTop = hudTop;
      marginLeft = hudSide;
      marginRight = hudSide;
      marginBottom = hasAnyFooterContent ? Math.round(hudTop * 0.35) : hudTop;
      break;
    }

    case 'natgeo-portal': {
      // Iconic National Geographic golden-yellow portal border on deep gallery black
      outerFrameWidth = Math.max(14, Math.round(geoMean * 0.025 * settings.borderScale));
      const pad = Math.round(Math.max(baseMarginPx * 1.15, geoMean * 0.062 * settings.borderScale));
      marginLeft = Math.round(pad * sideFactor);
      marginRight = Math.round(pad * sideFactor);
      marginTop = Math.round(pad * topFactor);
      marginBottom = hasAnyFooterContent ? Math.round(pad * 0.4) : Math.round(pad * 1.1);
      break;
    }

    case 'overlay-glass': {
      // Zero canvas expansion! Keeps 100% original photo dimensions & aspect ratio.
      marginTop = 0;
      marginLeft = 0;
      marginRight = 0;
      marginBottom = 0;
      break;
    }
  }

  const isOverlay = settings.frameStyle === 'overlay-glass';

  let canvasWidth = photoW + marginLeft + marginRight;
  let canvasHeight = isOverlay ? photoH : photoH + marginTop + footerHeight + marginBottom;

  // Enforce Target Aspect Ratio if selected
  if (settings.targetAspect !== 'original' && !isOverlay) {
    const targetRatio = TARGET_ASPECT_VALUES[settings.targetAspect];
    const currentRatio = canvasWidth / Math.max(1, canvasHeight);
    if (currentRatio < targetRatio) {
      const desiredW = Math.round(canvasHeight * targetRatio);
      const extraW = desiredW - canvasWidth;
      marginLeft += Math.floor(extraW / 2);
      marginRight += extraW - Math.floor(extraW / 2);
      canvasWidth = desiredW;
    } else if (currentRatio > targetRatio) {
      const desiredH = Math.round(canvasWidth / targetRatio);
      const extraH = desiredH - canvasHeight;
      const topAdd = Math.floor(extraH * (settings.opticalBottomWeight ? 0.44 : 0.5));
      marginTop += topAdd;
      marginBottom += extraH - topAdd;
      canvasHeight = desiredH;
    }
  }

  const photoX = marginLeft;
  const photoY = marginTop;

  const isBleedSide = marginLeft < photoW * 0.015;
  const horizontalInset = isBleedSide ? Math.round(Math.min(photoW * 0.045, geoMean * 0.045)) : 0;

  let footerX = photoX + horizontalInset;
  let footerWidth = Math.max(100, photoW - horizontalInset * 2);
  let footerY = photoY + photoH;
  let effectiveFooterH = footerHeight;
  let glassCardRect: ComputedLayout['glassCardRect'];
  let headerBar: ComputedLayout['headerBar'];

  if (settings.frameStyle === 'glass-card') {
    const cardPad = Math.round(geoMean * 0.024 * settings.borderScale);
    const gx = Math.max(8, photoX - cardPad);
    const gy = Math.max(8, photoY - cardPad);
    const gw = photoW + cardPad * 2;
    const gh = photoH + cardPad + footerHeight + Math.round(cardPad * 0.55);
    const gr = Math.max(14, Math.round((settings.photoRadius / 1000) * geoMean) + Math.round(cardPad * 0.65));
    glassCardRect = { x: gx, y: gy, w: gw, h: gh, r: gr };
    footerX = photoX + Math.round(cardPad * 0.2);
    footerWidth = Math.max(100, photoW - Math.round(cardPad * 0.4));
    footerY = photoY + photoH + Math.round(cardPad * 0.25);
  } else if (settings.frameStyle === 'overlay-glass' && hasAnyFooterContent) {
    const pillMargin = Math.round(shortEdge * 0.032);
    const pillPadX = Math.round(geoMean * 0.032);
    const pillH = Math.round(Math.min(footerHeight * 0.9, shortEdge * 0.125));
    const gx = pillMargin;
    const gw = Math.max(120, photoW - pillMargin * 2);
    const gy = photoH - pillMargin - pillH;
    glassCardRect = { x: gx, y: gy, w: gw, h: pillH, r: Math.round(pillH * 0.22) };
    footerX = gx + pillPadX;
    footerWidth = Math.max(80, gw - pillPadX * 2);
    footerY = gy;
    effectiveFooterH = pillH;
  } else if (settings.frameStyle === 'cinema-letterbox' && hasAnyFooterContent) {
    const totalBottomSpace = canvasHeight - (photoY + photoH);
    footerY = photoY + photoH + Math.round((totalBottomSpace - footerHeight) / 2);
  } else if (
    settings.frameStyle === 'museum-mat' ||
    settings.frameStyle === 'gallery-frame' ||
    settings.frameStyle === 'ambient-blur' ||
    settings.frameStyle === 'editorial-offset'
  ) {
    footerY = photoY + photoH + Math.round((marginBottom - outerFrameWidth) * 0.22);
  }

  if (settings.frameStyle === 'magazine-cover' && headerHeight > 0) {
    headerBar = {
      x: photoX,
      y: Math.max(8, photoY - headerHeight),
      w: photoW,
      h: headerHeight,
    };
  }

  const spineX = photoX + photoW;
  const spineY = photoY;
  const spineHeight = photoH;

  const opticalUnit = Math.min(
    isSideSpine
      ? spineWidth * 0.85
      : effectiveFooterH > 0
        ? effectiveFooterH
        : geoMean * 0.09,
    photoW * 0.145
  );

  const photoRadiusPx = Math.round((settings.photoRadius / 1000) * geoMean);
  const innerStrokeWidth = Math.max(1, Math.round(geoMean * 0.00095));

  return {
    canvasWidth,
    canvasHeight,
    photoX,
    photoY,
    photoWidth: photoW,
    photoHeight: photoH,
    marginTop,
    marginLeft,
    marginRight,
    marginBottom,
    footerX,
    footerY,
    footerWidth,
    footerHeight: effectiveFooterH,
    outerFrameWidth,
    glassCardRect,
    headerBar,
    isSideSpine,
    spineX,
    spineY,
    spineWidth,
    spineHeight,
    effectiveComposition,
    adaptationNote,
    opticalUnit,
    photoRadiusPx,
    innerStrokeWidth,
  };
}
