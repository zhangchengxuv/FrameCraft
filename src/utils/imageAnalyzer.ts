import type { AspectBucket, ImageToneProfile } from '../types/frame';

function rgbToHex(r: number, g: number, b: number): string {
  const clamp = (v: number) => Math.max(0, Math.min(255, Math.round(v)));
  return (
    '#' +
    [clamp(r), clamp(g), clamp(b)]
      .map((v) => v.toString(16).padStart(2, '0'))
      .join('')
  );
}

function rgbToHsl(r: number, g: number, b: number): [number, number, number] {
  const rn = r / 255;
  const gn = g / 255;
  const bn = b / 255;
  const max = Math.max(rn, gn, bn);
  const min = Math.min(rn, gn, bn);
  const l = (max + min) / 2;
  let h = 0;
  let s = 0;

  if (max !== min) {
    const d = max - min;
    s = l > 0.5 ? d / (2 - max - min) : d / (max + min);
    switch (max) {
      case rn:
        h = (gn - bn) / d + (gn < bn ? 6 : 0);
        break;
      case gn:
        h = (bn - rn) / d + 2;
        break;
      default:
        h = (rn - gn) / d + 4;
        break;
    }
    h /= 6;
  }

  return [h * 360, s, l];
}

function hslToHex(h: number, s: number, l: number): string {
  const hn = ((h % 360) + 360) % 360 / 360;
  const q = l < 0.5 ? l * (1 + s) : l + s - l * s;
  const p = 2 * l - q;
  const hue2rgb = (t: number) => {
    let tt = t;
    if (tt < 0) tt += 1;
    if (tt > 1) tt -= 1;
    if (tt < 1 / 6) return p + (q - p) * 6 * tt;
    if (tt < 1 / 2) return q;
    if (tt < 2 / 3) return p + (q - p) * (2 / 3 - tt) * 6;
    return p;
  };
  const r = s === 0 ? l : hue2rgb(hn + 1 / 3);
  const g = s === 0 ? l : hue2rgb(hn);
  const b = s === 0 ? l : hue2rgb(hn - 1 / 3);
  return rgbToHex(r * 255, g * 255, b * 255);
}

function colorDist(a: [number, number, number], b: [number, number, number]): number {
  const dr = a[0] - b[0];
  const dg = a[1] - b[1];
  const db = a[2] - b[2];
  return Math.sqrt(dr * dr * 0.3 + dg * dg * 0.59 + db * db * 0.11);
}

export function classifyAspectBucket(width: number, height: number): AspectBucket {
  const ratio = width / Math.max(1, height);
  if (ratio >= 1.95) return 'panoramic';
  if (ratio >= 1.18) return 'landscape';
  if (ratio >= 0.85) return 'square';
  if (ratio >= 0.62) return 'portrait';
  return 'tall';
}

export function describeAspectBucket(bucket: AspectBucket, width: number, height: number): string {
  const ratio = width / Math.max(1, height);
  const ratioLabel = formatRatioApprox(ratio);
  switch (bucket) {
    case 'panoramic':
      return `宽银幕 · ${ratioLabel}`;
    case 'landscape':
      return `横构图 · ${ratioLabel}`;
    case 'square':
      return `方画幅 · ${ratioLabel}`;
    case 'portrait':
      return `竖构图 · ${ratioLabel}`;
    case 'tall':
      return `修长竖屏 · ${ratioLabel}`;
  }
}

export function formatRatioApprox(ratio: number): string {
  const known: Array<[number, string]> = [
    [2.39, '2.39:1'],
    [2.35, '2.35:1'],
    [2.7, '65:24'],
    [21 / 9, '21:9'],
    [16 / 9, '16:9'],
    [3 / 2, '3:2'],
    [4 / 3, '4:3'],
    [5 / 4, '5:4'],
    [1, '1:1'],
    [4 / 5, '4:5'],
    [3 / 4, '3:4'],
    [2 / 3, '2:3'],
    [9 / 16, '9:16'],
    [9 / 20, '9:20'],
  ];
  let best = known[0];
  let minDiff = Infinity;
  for (const item of known) {
    const diff = Math.abs(ratio - item[0]);
    if (diff < minDiff) {
      minDiff = diff;
      best = item;
    }
  }
  if (minDiff < 0.065) return best[1];
  return ratio >= 1 ? `${ratio.toFixed(2)}:1` : `1:${(1 / ratio).toFixed(2)}`;
}

/**
 * Analyzes image luminance, edge contrast, warmth, saturation, and curated 5-color palette
 * to recommend the most suitable artistic border style & harmonized paper tints.
 */
export function analyzeImageTone(
  img: HTMLImageElement,
  aspectBucket: AspectBucket,
  detectedMake: string
): ImageToneProfile {
  const sampleSize = 80;
  const canvas = document.createElement('canvas');
  canvas.width = sampleSize;
  canvas.height = sampleSize;
  const ctx = canvas.getContext('2d', { willReadFrequently: true });

  if (!ctx) {
    return {
      avgLuminance: 128,
      edgeLuminance: 128,
      warmth: 0,
      saturation: 0.3,
      dominantColors: ['#3a3d42', '#737982', '#b9bec7', '#1e2024'],
      paletteSwatches: ['#1e2024', '#49505a', '#7c8490', '#b2b8c2', '#dfe3e8'],
      harmonizedTintLight: '#F4F3F0',
      harmonizedTintDark: '#141518',
      moodTag: '均衡影调',
      recommendedPresetId: /nikon/i.test(detectedMake) ? 'nikon-heritage' : 'zeiss-pure',
      recommendationReason: '影调均衡，适合经典纯净边框。',
    };
  }

  ctx.drawImage(img, 0, 0, sampleSize, sampleSize);
  const { data } = ctx.getImageData(0, 0, sampleSize, sampleSize);

  let totalLum = 0;
  let edgeLum = 0;
  let edgeCount = 0;
  let totalSat = 0;
  let totalWarmth = 0;
  let totalR = 0;
  let totalG = 0;
  let totalB = 0;

  // 5x5x5 = 125 color histogram buckets for nuanced palette extraction
  const buckets = new Map<
    number,
    { count: number; r: number; g: number; b: number; satSum: number }
  >();

  const totalPixels = sampleSize * sampleSize;
  for (let y = 0; y < sampleSize; y++) {
    for (let x = 0; x < sampleSize; x++) {
      const i = (y * sampleSize + x) * 4;
      const r = data[i];
      const g = data[i + 1];
      const b = data[i + 2];
      const lum = 0.2126 * r + 0.7152 * g + 0.0722 * b;
      totalLum += lum;
      totalR += r;
      totalG += g;
      totalB += b;

      if (x < 5 || x >= sampleSize - 5 || y < 5 || y >= sampleSize - 5) {
        edgeLum += lum;
        edgeCount++;
      }

      const [, s] = rgbToHsl(r, g, b);
      totalSat += s;
      totalWarmth += (r - b) / 255;

      const rq = Math.min(4, Math.floor((r / 256) * 5));
      const gq = Math.min(4, Math.floor((g / 256) * 5));
      const bq = Math.min(4, Math.floor((b / 256) * 5));
      const key = rq * 25 + gq * 5 + bq;
      const entry = buckets.get(key);
      if (entry) {
        entry.count++;
        entry.r += r;
        entry.g += g;
        entry.b += b;
        entry.satSum += s;
      } else {
        buckets.set(key, { count: 1, r, g, b, satSum: s });
      }
    }
  }

  const avgLuminance = totalLum / totalPixels;
  const avgEdgeLum = edgeLum / Math.max(1, edgeCount);
  const saturation = totalSat / totalPixels;
  const warmth = Math.max(-1, Math.min(1, (totalWarmth / totalPixels) * 2.2));

  // Score buckets by prevalence + subtle visual richness for artistic color palette dots
  const candidates = Array.from(buckets.values())
    .map((b) => {
      const rgb: [number, number, number] = [b.r / b.count, b.g / b.count, b.b / b.count];
      const avgS = b.satSum / b.count;
      const lum = 0.2126 * rgb[0] + 0.7152 * rgb[1] + 0.0722 * rgb[2];
      return {
        rgb,
        lum,
        count: b.count,
        score: b.count * (1 + avgS * 1.4),
      };
    })
    .sort((a, b) => b.score - a.score);

  const dominantColors = candidates.slice(0, 4).map((c) => rgbToHex(...c.rgb));

  // Pick 5 visually distinct palette colors sorted from deep to light (artistic color strip!)
  const picked: Array<{ rgb: [number, number, number]; lum: number }> = [];
  for (const minDist of [36, 22, 10, 0]) {
    for (const c of candidates) {
      if (picked.length >= 5) break;
      if (picked.every((p) => colorDist(p.rgb, c.rgb) >= minDist)) {
        picked.push({ rgb: c.rgb, lum: c.lum });
      }
    }
    if (picked.length >= 5) break;
  }
  picked.sort((a, b) => a.lum - b.lum);
  const paletteSwatches = picked.map((p) => rgbToHex(...p.rgb));

  // Refined low-saturation Morandi paper tint derived from photo's overall hue
  const avgR = totalR / totalPixels;
  const avgG = totalG / totalPixels;
  const avgB = totalB / totalPixels;
  const [avgH, avgS] = rgbToHsl(avgR, avgG, avgB);
  const subtleSat = Math.min(0.15, Math.max(0.035, avgS * 0.34));
  const harmonizedTintLight = hslToHex(avgH, subtleSat, 0.945);
  const harmonizedTintDark = hslToHex(avgH, Math.min(0.18, subtleSat * 1.2), 0.088);

  // Intelligent Genre & Artistic Border Recommendation
  let moodTag = '均衡自然影调';
  let recommendedPresetId = /nikon/i.test(detectedMake) ? 'nikon-heritage' : 'zeiss-pure';
  let recommendationReason = '影调干净通透，推荐品牌经典纯净边框，突出器材质感。';

  if (aspectBucket === 'panoramic') {
    moodTag = avgLuminance < 115 ? '暗调宽银幕电影感' : '宽画幅全景叙事';
    recommendedPresetId = 'cinema-scope';
    recommendationReason =
      '检测到宽银幕比例，推荐「宽银幕诗意」上下丝绒黑遮幅与片尾单行排版，强化电影叙事感。';
  } else if (avgLuminance < 82 || (avgLuminance < 102 && avgEdgeLum < 75)) {
    moodTag = warmth < -0.05 ? '冷调暗夜 / 夜景' : '低调暗光 / 氛围';
    recommendedPresetId = 'nocturne-dark';
    recommendationReason =
      '画面暗部与边缘较深，纯白边框易刺眼割裂；推荐「暗夜暗房」微颗粒曜黑卡纸保护暗部层次。';
  } else if (saturation > 0.38 && warmth > 0.14) {
    moodTag = '浓郁暖色 / 氛围光影';
    recommendedPresetId = 'chromatic-palette';
    recommendationReason =
      '画面色彩温暖富有层次，推荐「色彩色卡」提取画面 5 色圆点与暖白画廊纸呼应。';
  } else if (avgLuminance > 175 && saturation < 0.24) {
    moodTag = '高调极简 / 留白建筑';
    recommendedPresetId = 'minimal-tinted';
    recommendationReason =
      '高调克制影调，推荐「莫兰迪同色」自动提取低饱和同色卡纸与极细外框线，和谐高级。';
  } else if (warmth > 0.08 && avgLuminance >= 105 && avgLuminance <= 180) {
    moodTag = '温润人文 / 暖光质感';
    recommendedPresetId = 'museum-mat';
    recommendationReason =
      '画面温润柔和，推荐「画廊典藏」无酸棉纸肌理 + 立体卡纸凹槽 + 衬线居中题记。';
  } else if (/vivo/i.test(detectedMake)) {
    moodTag = '清透现代 / 蔡司影像';
    recommendedPresetId = 'zeiss-pure';
    recommendationReason = '识别为 vivo 蔡司影像作品，推荐「蔡司纯净」精致留白与官方蓝标排版。';
  } else if (/nikon/i.test(detectedMake)) {
    moodTag = '扎实纪实 / 尼康影调';
    recommendedPresetId = 'nikon-heritage';
    recommendationReason = '识别为尼康相机作品，推荐「尼康工坊」取景器角标与精密等宽排版。';
  }

  return {
    avgLuminance,
    edgeLuminance: avgEdgeLum,
    warmth,
    saturation,
    dominantColors,
    paletteSwatches,
    harmonizedTintLight,
    harmonizedTintDark,
    moodTag,
    recommendedPresetId,
    recommendationReason,
  };
}
