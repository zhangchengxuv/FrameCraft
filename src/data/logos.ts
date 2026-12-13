import type { LogoId, LogoToneMode } from '../types/frame';

export interface LogoMeta {
  id: LogoId;
  label: string;
  group: 'smart' | 'featured' | 'brands' | 'other';
  shortTag?: string;
  file?: string;
  /** Default height multiplier relative to footer height so visual weight stays balanced */
  visualHeightFactor?: number;
  /** Whether the logo is naturally dark ink that should brighten to white on dark backgrounds */
  invertBlackOnDark?: boolean;
  /** Whether it's a filled badge (e.g. Nikon yellow box, ZEISS blue shield, Leica red dot) */
  isBadge?: boolean;
}

export const LOGO_CATALOG: LogoMeta[] = [
  { id: 'auto', label: '自动识别 (按 EXIF)', group: 'smart', shortTag: 'AUTO' },

  // 主力设备专属官方矢量 Logo：尼康 & vivo X200 Pro mini (蔡司)
  {
    id: 'nikon-classic',
    label: 'Nikon 经典黄标',
    group: 'featured',
    shortTag: '官方',
    file: '/logos/nikon-classic.svg',
    visualHeightFactor: 0.44,
    isBadge: true,
  },
  {
    id: 'nikon-z',
    label: 'Nikon | Z 联标',
    group: 'featured',
    shortTag: 'Z 系列',
    file: '/logos/nikon-z.svg',
    visualHeightFactor: 0.28,
    invertBlackOnDark: true,
  },
  {
    id: 'nikon-z-mark',
    label: 'Nikon Z 徽章',
    group: 'featured',
    shortTag: 'Z 标',
    file: '/logos/nikon-z-mark.svg',
    visualHeightFactor: 0.36,
    invertBlackOnDark: true,
  },
  {
    id: 'nikon-minimal',
    label: 'Nikon 纯净字标',
    group: 'featured',
    shortTag: '尼康',
    file: '/logos/nikon-wordmark.svg',
    visualHeightFactor: 0.28,
    invertBlackOnDark: true,
  },
  {
    id: 'nikkor',
    label: 'NIKKOR 尼克尔',
    group: 'featured',
    shortTag: '镜头',
    file: '/logos/nikkor.svg',
    visualHeightFactor: 0.24,
    invertBlackOnDark: true,
  },
  {
    id: 'zeiss',
    label: 'ZEISS 官方蓝标',
    group: 'featured',
    shortTag: '蔡司',
    file: '/logos/zeiss.svg',
    visualHeightFactor: 0.44,
    isBadge: true,
  },
  {
    id: 'zeiss-tstar',
    label: 'ZEISS T* 镀膜标',
    group: 'featured',
    shortTag: 'T* 镀膜',
    file: '/logos/zeiss-tstar.svg',
    visualHeightFactor: 0.42,
    isBadge: true,
  },
  {
    id: 'vivo-zeiss',
    label: 'vivo | ZEISS 联名',
    group: 'featured',
    shortTag: 'X200',
    file: '/logos/vivo-zeiss.svg',
    visualHeightFactor: 0.34,
    invertBlackOnDark: true,
  },
  {
    id: 'vivo',
    label: 'vivo 官方字标',
    group: 'featured',
    shortTag: 'vivo',
    file: '/logos/vivo.svg',
    visualHeightFactor: 0.25,
  },

  // 其他主流相机/手机品牌官方矢量 Logo
  {
    id: 'leica',
    label: 'Leica 徕卡',
    group: 'brands',
    file: '/logos/leica.svg',
    visualHeightFactor: 0.44,
    isBadge: true,
  },
  {
    id: 'sony',
    label: 'SONY 索尼',
    group: 'brands',
    file: '/logos/sony.svg',
    visualHeightFactor: 0.22,
    invertBlackOnDark: true,
  },
  {
    id: 'canon',
    label: 'Canon 佳能',
    group: 'brands',
    file: '/logos/canon.svg',
    visualHeightFactor: 0.26,
  },
  {
    id: 'fujifilm',
    label: 'FUJIFILM 富士',
    group: 'brands',
    file: '/logos/fujifilm.svg',
    visualHeightFactor: 0.23,
    invertBlackOnDark: true,
  },
  {
    id: 'hasselblad',
    label: 'HASSELBLAD 哈苏',
    group: 'brands',
    file: '/logos/hasselblad.svg',
    visualHeightFactor: 0.17,
    invertBlackOnDark: true,
  },
  {
    id: 'ricoh',
    label: 'RICOH 理光',
    group: 'brands',
    file: '/logos/ricoh.svg',
    visualHeightFactor: 0.28,
  },
  {
    id: 'apple',
    label: 'Apple / iPhone',
    group: 'brands',
    file: '/logos/apple.svg',
    visualHeightFactor: 0.38,
    invertBlackOnDark: true,
  },

  { id: 'custom', label: '自定义 Logo (上传)', group: 'other' },
  { id: 'none', label: '不显示 Logo', group: 'other' },
];

const svgRawCache = new Map<string, Promise<string>>();
const logoImageCache = new Map<string, Promise<{ img: HTMLImageElement; aspectRatio: number; visualHeightFactor: number }>>();

async function fetchSvgSource(url: string): Promise<string> {
  let p = svgRawCache.get(url);
  if (!p) {
    p = fetch(url).then((res) => {
      if (!res.ok) throw new Error(`Failed to fetch logo ${url}`);
      return res.text();
    });
    svgRawCache.set(url, p);
  }
  return p;
}

/**
 * Recolors official SVG markup cleanly for dark backgrounds and monochrome art modes
 * while preserving original authentic vector paths.
 */
function adaptSvgColors(
  rawSvg: string,
  meta: LogoMeta,
  isDarkBg: boolean,
  tone: LogoToneMode
): string {
  let svg = rawSvg;
  const fg = isDarkBg ? '#F2F3F7' : '#181A1F';
  const badgeInner = isDarkBg ? '#111215' : '#FFFFFF';

  if (tone === 'monochrome') {
    if (meta.id === 'zeiss' || meta.id === 'zeiss-tstar' || meta.id === 'vivo-zeiss') {
      // Convert blue ZEISS shield to subtle neutral slate/charcoal, red T* & vivo to fg
      const shieldTone = isDarkBg ? '#383B44' : '#262932';
      svg = svg
        .replace(/#141E8C/gi, shieldTone)
        .replace(/#D51E24/gi, fg)
        .replace(/#415fff/gi, fg)
        .replace(/#111111/gi, fg)
        .replace(/#9A9EA6/gi, isDarkBg ? 'rgba(242,243,247,0.35)' : 'rgba(24,26,31,0.3)');
    } else if (meta.id === 'nikon-classic') {
      // Elegant monochrome Nikon square
      const boxFill = isDarkBg ? '#2C2F36' : '#1A1C22';
      const textFill = '#F4F5F7';
      // Hide yellow gradients by replacing rect & gradient paths with crisp matte box
      svg = svg
        .replace(/fill="#FFE100"/gi, `fill="${boxFill}"`)
        .replace(/fill="url\(#gradient\d+\)"/gi, 'fill="none"')
        .replace(/fill="#150301"/gi, `fill="${textFill}"`);
    } else if (meta.id === 'leica') {
      const circleFill = isDarkBg ? '#363942' : '#23252C';
      svg = svg.replace(/#ed1c24/gi, circleFill);
    } else {
      // General monochrome recoloring for wordmarks & brand logos
      svg = svg
        .replace(/fill\s*:\s*rgb\(\s*55\s*,\s*53\s*,\s*53\s*\)/gi, `fill:${fg}`)
        .replace(/fill\s*:\s*#[0-9a-fA-F]{3,6}/gi, `fill:${fg}`)
        .replace(/fill="(?!none|white|#fff|#ffffff)[^"]+"/gi, `fill="${fg}"`);
      // If monochrome inverted white text is inside badge
      void badgeInner;
    }
    return svg;
  }

  // Brand Original Color Mode: adapt black wordmarks to crisp white on dark backgrounds
  if (isDarkBg && meta.invertBlackOnDark) {
    svg = svg
      .replace(/fill\s*:\s*#000000/gi, `fill:${fg}`)
      .replace(/fill\s*:\s*#000\b/gi, `fill:${fg}`)
      .replace(/fill\s*:\s*rgb\(\s*55\s*,\s*53\s*,\s*53\s*\)/gi, `fill:${fg}`)
      .replace(/fill="#000000"/gi, `fill="${fg}"`)
      .replace(/fill="#000"/gi, `fill="${fg}"`)
      .replace(/fill="#111111"/gi, `fill="${fg}"`)
      .replace(/fill="#150301"/gi, `fill="${fg}"`)
      .replace(/#9A9EA6/gi, 'rgba(242,243,247,0.35)');
  }

  return svg;
}

function parseSvgAspectRatio(svgText: string, fallback = 1): number {
  const vbMatch = svgText.match(/viewBox\s*=\s*["']\s*([-\d.]+)\s+([-\d.]+)\s+([\d.]+)\s+([\d.]+)\s*["']/i);
  if (vbMatch) {
    const w = parseFloat(vbMatch[3]);
    const h = parseFloat(vbMatch[4]);
    if (w > 0 && h > 0) return w / h;
  }
  const wMatch = svgText.match(/\bwidth\s*=\s*["']([\d.]+)/i);
  const hMatch = svgText.match(/\bheight\s*=\s*["']([\d.]+)/i);
  if (wMatch && hMatch) {
    const w = parseFloat(wMatch[1]);
    const h = parseFloat(hMatch[1]);
    if (w > 0 && h > 0) return w / h;
  }
  return fallback;
}

export function getLogoMeta(logoId: LogoId): LogoMeta | undefined {
  return LOGO_CATALOG.find((l) => l.id === logoId);
}

export function loadLogoImage(
  logoId: LogoId,
  detectedLogoId: LogoId,
  isDarkBg: boolean,
  tone: LogoToneMode,
  customLogoDataUrl: string | null
): Promise<{ img: HTMLImageElement; aspectRatio: number; visualHeightFactor: number } | null> {
  const effectiveId: LogoId = logoId === 'auto' ? detectedLogoId : logoId;

  if (effectiveId === 'none' || effectiveId === 'auto') {
    return Promise.resolve(null);
  }

  if (effectiveId === 'custom') {
    if (!customLogoDataUrl) return Promise.resolve(null);
    const cacheKey = `custom:${customLogoDataUrl.slice(0, 64)}:${customLogoDataUrl.length}`;
    let promise = logoImageCache.get(cacheKey);
    if (!promise) {
      promise = new Promise((resolve, reject) => {
        const img = new Image();
        img.onload = () =>
          resolve({
            img,
            aspectRatio: img.naturalWidth / Math.max(1, img.naturalHeight),
            visualHeightFactor: 0.36,
          });
        img.onerror = reject;
        img.src = customLogoDataUrl;
      });
      logoImageCache.set(cacheKey, promise);
    }
    return promise;
  }

  const meta = getLogoMeta(effectiveId);
  if (!meta?.file) return Promise.resolve(null);

  const cacheKey = `${effectiveId}:${isDarkBg ? 'dark' : 'light'}:${tone}`;
  let promise = logoImageCache.get(cacheKey);
  if (!promise) {
    promise = fetchSvgSource(meta.file).then((rawSvg) => {
      const adapted = adaptSvgColors(rawSvg, meta, isDarkBg, tone);
      const ratio = parseSvgAspectRatio(adapted, 1);
      const dataUrl = `data:image/svg+xml;charset=utf-8,${encodeURIComponent(adapted)}`;
      return new Promise((resolve, reject) => {
        const img = new Image();
        img.onload = () =>
          resolve({
            img,
            aspectRatio: ratio,
            visualHeightFactor: meta.visualHeightFactor ?? 0.34,
          });
        img.onerror = reject;
        img.src = dataUrl;
      });
    });
    logoImageCache.set(cacheKey, promise);
  }

  return promise;
}
