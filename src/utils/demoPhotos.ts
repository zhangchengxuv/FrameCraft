import type { ExifData, LogoId, PhotoItem } from '../types/frame';
import { analyzeImageTone, classifyAspectBucket } from './imageAnalyzer';

interface DemoSpec {
  id: string;
  name: string;
  width: number;
  height: number;
  exif: ExifData;
  detectedLogoId: LogoId;
  draw: (ctx: CanvasRenderingContext2D, w: number, h: number) => void;
}

const DEMO_SPECS: DemoSpec[] = [
  {
    id: 'demo-nikon-night',
    name: 'DSC_8421_NikonZ6II_NightStreet.jpg',
    width: 1500,
    height: 1000, // 3:2 landscape
    detectedLogoId: 'nikon-z',
    exif: {
      make: 'Nikon',
      model: 'Nikon Z6 II',
      lens: 'NIKKOR Z 50mm f/1.8 S',
      focalLength: '50mm',
      focalLength35mm: '50mm',
      aperture: 'f/1.8',
      shutterSpeed: '1/125s',
      iso: 'ISO 1600',
      exposureBias: '-0.3 EV',
      dateTaken: '2026.11.24',
      rawDate: new Date(2026, 10, 24, 21, 18),
      customTitle: '雨夜蓝调 · 街头',
      customSubtitle: 'SHANGHAI',
    },
    draw: (ctx, w, h) => {
      // Deep moody blue-hour cyberpunk street scene
      const sky = ctx.createLinearGradient(0, 0, 0, h);
      sky.addColorStop(0, '#070B17');
      sky.addColorStop(0.52, '#121E36');
      sky.addColorStop(0.68, '#1B253A');
      sky.addColorStop(1, '#090C12');
      ctx.fillStyle = sky;
      ctx.fillRect(0, 0, w, h);

      // Distant city silhouette
      ctx.fillStyle = '#0A1020';
      const buildings = [
        [0, 0.36, 0.14], [0.12, 0.28, 0.12], [0.23, 0.42, 0.11],
        [0.36, 0.22, 0.13], [0.48, 0.34, 0.16], [0.65, 0.19, 0.12],
        [0.77, 0.31, 0.13], [0.89, 0.26, 0.14],
      ];
      buildings.forEach(([x, top, bw]) => {
        ctx.fillRect(x * w, top * h, bw * w, h * (0.68 - top));
      });

      // Warm amber and cyan neon reflections
      const drawGlow = (x: number, y: number, r: number, color: string) => {
        const g = ctx.createRadialGradient(x, y, 2, x, y, r);
        g.addColorStop(0, color);
        g.addColorStop(1, 'rgba(0,0,0,0)');
        ctx.fillStyle = g;
        ctx.beginPath();
        ctx.arc(x, y, r, 0, Math.PI * 2);
        ctx.fill();
      };
      drawGlow(w * 0.28, h * 0.52, w * 0.18, 'rgba(255, 165, 56, 0.45)');
      drawGlow(w * 0.72, h * 0.46, w * 0.22, 'rgba(38, 198, 218, 0.35)');
      drawGlow(w * 0.53, h * 0.56, w * 0.14, 'rgba(255, 82, 82, 0.32)');

      // Wet street bokeh streaks
      for (let i = 0; i < 42; i++) {
        const x = ((i * 97) % 100) / 100 * w;
        const y = h * 0.68 + ((i * 53) % 30) / 100 * h;
        const rad = 8 + (i % 5) * 6;
        const col = i % 3 === 0 ? 'rgba(255,193,94,0.34)' : i % 3 === 1 ? 'rgba(64,224,208,0.28)' : 'rgba(255,107,107,0.26)';
        ctx.fillStyle = col;
        ctx.beginPath();
        ctx.ellipse(x, y, rad * 1.4, rad * 0.35, 0, 0, Math.PI * 2);
        ctx.fill();
      }

      // Street light orbs
      const orbs = [
        [0.24, 0.49, 14, '#FFE0A3'],
        [0.41, 0.54, 10, '#FF9E7D'],
        [0.68, 0.44, 16, '#80F2FF'],
        [0.82, 0.52, 12, '#FFD27D'],
      ] as const;
      orbs.forEach(([ox, oy, r, col]) => {
        ctx.fillStyle = col;
        ctx.beginPath();
        ctx.arc(ox * w, oy * h, r, 0, Math.PI * 2);
        ctx.fill();
      });
    },
  },
  {
    id: 'demo-vivo-portrait',
    name: 'IMG_20261205_vivoX200Promini_WarmCafe.jpg',
    width: 1080,
    height: 1440, // 3:4 portrait (vivo default)
    detectedLogoId: 'zeiss-tstar',
    exif: {
      make: 'vivo',
      model: 'vivo X200 Pro mini',
      lens: 'ZEISS Vario-Tessar',
      focalLength: '23.0mm',
      focalLength35mm: '70mm',
      aperture: 'f/2.6',
      shutterSpeed: '1/320s',
      iso: 'ISO 64',
      exposureBias: '+0.3 EV',
      dateTaken: '2026.12.05',
      rawDate: new Date(2026, 11, 5, 15, 42),
      customTitle: '午后暖光',
      customSubtitle: 'ZEISS Natural Color',
    },
    draw: (ctx, w, h) => {
      // Warm sunlit Japanese cafe / autumn daylight aesthetic
      const bg = ctx.createLinearGradient(0, 0, w, h);
      bg.addColorStop(0, '#F5E7D3');
      bg.addColorStop(0.55, '#E3C39D');
      bg.addColorStop(1, '#B8875B');
      ctx.fillStyle = bg;
      ctx.fillRect(0, 0, w, h);

      // Diagonal sunlit window blinds
      ctx.save();
      ctx.fillStyle = 'rgba(255, 249, 238, 0.34)';
      for (let i = -2; i < 9; i++) {
        ctx.beginPath();
        ctx.moveTo(0, i * h * 0.14);
        ctx.lineTo(w, i * h * 0.14 + h * 0.2);
        ctx.lineTo(w, i * h * 0.14 + h * 0.27);
        ctx.lineTo(0, i * h * 0.14 + h * 0.07);
        ctx.closePath();
        ctx.fill();
      }
      ctx.restore();

      // Minimalist wooden table & ceramic vase silhouette
      ctx.fillStyle = '#7E5434';
      ctx.fillRect(0, h * 0.72, w, h * 0.28);

      // Ceramic vase
      ctx.fillStyle = '#F6F1E9';
      ctx.beginPath();
      ctx.ellipse(w * 0.52, h * 0.62, w * 0.13, h * 0.13, 0, 0, Math.PI * 2);
      ctx.fill();
      ctx.fillRect(w * 0.46, h * 0.43, w * 0.12, h * 0.1);

      // Soft botanical branch shadow
      ctx.strokeStyle = '#5B432C';
      ctx.lineWidth = 6;
      ctx.beginPath();
      ctx.moveTo(w * 0.52, h * 0.44);
      ctx.quadraticCurveTo(w * 0.44, h * 0.28, w * 0.34, h * 0.19);
      ctx.moveTo(w * 0.52, h * 0.44);
      ctx.quadraticCurveTo(w * 0.62, h * 0.3, w * 0.7, h * 0.22);
      ctx.stroke();

      // Golden bokeh sun flare
      const flare = ctx.createRadialGradient(w * 0.22, h * 0.2, 10, w * 0.22, h * 0.2, w * 0.55);
      flare.addColorStop(0, 'rgba(255, 252, 240, 0.65)');
      flare.addColorStop(1, 'rgba(255, 240, 210, 0)');
      ctx.fillStyle = flare;
      ctx.fillRect(0, 0, w, h);
    },
  },
  {
    id: 'demo-nikon-cinema',
    name: 'DSC_0912_NikonZf_Cinema235.jpg',
    width: 1880,
    height: 800, // 2.35:1 panoramic cinema
    detectedLogoId: 'nikon-classic',
    exif: {
      make: 'Nikon',
      model: 'Nikon Zf',
      lens: 'NIKKOR Z 40mm f/2 (SE)',
      focalLength: '40mm',
      focalLength35mm: '40mm',
      aperture: 'f/2.8',
      shutterSpeed: '1/500s',
      iso: 'ISO 200',
      exposureBias: '0.0 EV',
      dateTaken: '2026.12.01',
      rawDate: new Date(2026, 11, 1, 17, 15),
      customTitle: '海平面 · 黄昏序曲',
      customSubtitle: 'XPAN CROP',
    },
    draw: (ctx, w, h) => {
      // Wide cinematic coastal dusk gradient
      const grad = ctx.createLinearGradient(0, 0, 0, h);
      grad.addColorStop(0, '#1B2838');
      grad.addColorStop(0.45, '#3E5C76');
      grad.addColorStop(0.68, '#D48C70');
      grad.addColorStop(0.75, '#F2C594');
      grad.addColorStop(0.76, '#1E2C3A');
      grad.addColorStop(1, '#0F1720');
      ctx.fillStyle = grad;
      ctx.fillRect(0, 0, w, h);

      // Distant mountain headland
      ctx.fillStyle = '#182430';
      ctx.beginPath();
      ctx.moveTo(0, h * 0.76);
      ctx.lineTo(w * 0.16, h * 0.64);
      ctx.lineTo(w * 0.34, h * 0.72);
      ctx.lineTo(w * 0.45, h * 0.76);
      ctx.closePath();
      ctx.fill();

      // Sun shimmer on ocean
      const sun = ctx.createRadialGradient(w * 0.68, h * 0.71, 6, w * 0.68, h * 0.71, w * 0.22);
      sun.addColorStop(0, 'rgba(255, 240, 200, 0.9)');
      sun.addColorStop(1, 'rgba(255, 200, 140, 0)');
      ctx.fillStyle = sun;
      ctx.fillRect(0, 0, w, h);

      // Subtle horizon sea glints
      ctx.fillStyle = 'rgba(255, 220, 170, 0.38)';
      for (let i = 0; i < 16; i++) {
        const y = h * 0.77 + i * 10;
        const span = Math.max(20, 190 - i * 10);
        ctx.fillRect(w * 0.68 - span / 2, y, span, 2.5);
      }
    },
  },
  {
    id: 'demo-vivo-tall',
    name: 'IMG_20261210_vivoX200Promini_9x16.jpg',
    width: 900,
    height: 1600, // 9:16 tall vertical phone shot
    detectedLogoId: 'zeiss',
    exif: {
      make: 'vivo',
      model: 'vivo X200 Pro mini',
      lens: 'ZEISS APO Telephoto',
      focalLength: '15.0mm',
      focalLength35mm: '85mm',
      aperture: 'f/2.6',
      shutterSpeed: '1/1000s',
      iso: 'ISO 50',
      exposureBias: '-0.7 EV',
      dateTaken: '2026.12.10',
      rawDate: new Date(2026, 11, 10, 17, 50),
      customTitle: '云端建筑',
      customSubtitle: '85mm Telephoto',
    },
    draw: (ctx, w, h) => {
      // Clean high-key minimalist sky + architectural geometry
      const sky = ctx.createLinearGradient(0, 0, 0, h);
      sky.addColorStop(0, '#DCE7F2');
      sky.addColorStop(0.6, '#EFF3F7');
      sky.addColorStop(1, '#E6DDD6');
      ctx.fillStyle = sky;
      ctx.fillRect(0, 0, w, h);

      // Minimalist glass skyscraper diagonal facade
      ctx.fillStyle = '#C7D3DF';
      ctx.beginPath();
      ctx.moveTo(w * 0.25, h);
      ctx.lineTo(w * 0.54, h * 0.16);
      ctx.lineTo(w, h * 0.28);
      ctx.lineTo(w, h);
      ctx.closePath();
      ctx.fill();

      ctx.fillStyle = '#9FB0C2';
      ctx.beginPath();
      ctx.moveTo(w * 0.25, h);
      ctx.lineTo(w * 0.54, h * 0.16);
      ctx.lineTo(w * 0.62, h * 0.18);
      ctx.lineTo(w * 0.38, h);
      ctx.closePath();
      ctx.fill();

      // Subtle architectural grid lines
      ctx.strokeStyle = 'rgba(255, 255, 255, 0.5)';
      ctx.lineWidth = 2;
      for (let i = 1; i <= 14; i++) {
        const y = h * 0.24 + i * (h * 0.055);
        ctx.beginPath();
        ctx.moveTo(w * 0.4, y);
        ctx.lineTo(w, y + h * 0.05);
        ctx.stroke();
      }
    },
  },
];

export async function generateDemoPhotos(): Promise<PhotoItem[]> {
  const results: PhotoItem[] = [];

  for (const spec of DEMO_SPECS) {
    const canvas = document.createElement('canvas');
    canvas.width = spec.width;
    canvas.height = spec.height;
    const ctx = canvas.getContext('2d');
    if (ctx) {
      spec.draw(ctx, spec.width, spec.height);
    }
    const dataUrl = canvas.toDataURL('image/jpeg', 0.92);
    const img = await new Promise<HTMLImageElement>((resolve, reject) => {
      const el = new Image();
      el.onload = () => resolve(el);
      el.onerror = reject;
      el.src = dataUrl;
    });

    const aspectBucket = classifyAspectBucket(spec.width, spec.height);
    const toneProfile = analyzeImageTone(img, aspectBucket, spec.exif.make);

    results.push({
      id: spec.id,
      name: spec.name,
      objectUrl: dataUrl,
      image: img,
      width: spec.width,
      height: spec.height,
      aspectRatio: spec.width / spec.height,
      aspectBucket,
      exif: { ...spec.exif },
      detectedLogoId: spec.detectedLogoId,
      toneProfile,
      customSettings: null,
      isDemo: true,
    });
  }

  return results;
}
