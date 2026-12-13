import exifr from 'exifr';
import type { DateFormat, ExifData, LogoId } from '../types/frame';

/**
 * Known model code mappings (especially vivo X-series internal model codes & Nikon Z bodies).
 */
const VIVO_MODEL_MAP: Record<string, string> = {
  V2415A: 'vivo X200 Pro mini',
  V2415: 'vivo X200 Pro mini',
  V2405A: 'vivo X200 Pro',
  V2405DA: 'vivo X200 Pro',
  V2402A: 'vivo X200',
  V2419A: 'vivo X200s',
  V2454A: 'vivo X200 Ultra',
  V2366GA: 'vivo X100 Ultra',
  V2324A: 'vivo X100 Pro',
  V2309A: 'vivo X100',
  V2359A: 'vivo X100s',
};

const NIKON_MODEL_MAP: Record<string, string> = {
  'NIKON Z 6_2': 'Nikon Z6 II',
  'NIKON Z 6_3': 'Nikon Z6 III',
  'NIKON Z 7_2': 'Nikon Z7 II',
  'NIKON Z 50_2': 'Nikon Z50 II',
  'NIKON Z 5_2': 'Nikon Z5 II',
  'NIKON Z 8': 'Nikon Z8',
  'NIKON Z 9': 'Nikon Z9',
  'NIKON Z 6': 'Nikon Z6',
  'NIKON Z 7': 'Nikon Z7',
  'NIKON Z 5': 'Nikon Z5',
  'NIKON Z 50': 'Nikon Z50',
  'NIKON Z 30': 'Nikon Z30',
  'NIKON Z f': 'Nikon Zf',
  'NIKON Z fc': 'Nikon Zfc',
  'NIKON D850': 'Nikon D850',
  'NIKON D780': 'Nikon D780',
  'NIKON D750': 'Nikon D750',
};

export function normalizeCameraModel(makeRaw?: string, modelRaw?: string): {
  make: string;
  model: string;
} {
  const makeClean = (makeRaw || '').trim();
  let modelClean = (modelRaw || '').trim();

  if (!modelClean && !makeClean) {
    return { make: '', model: '' };
  }

  // Check exact vivo internal model code
  const upperModel = modelClean.toUpperCase();
  if (VIVO_MODEL_MAP[upperModel]) {
    return { make: 'vivo', model: VIVO_MODEL_MAP[upperModel] };
  }

  // Check exact Nikon mapping
  if (NIKON_MODEL_MAP[modelClean]) {
    return { make: 'Nikon', model: NIKON_MODEL_MAP[modelClean] };
  }
  if (NIKON_MODEL_MAP[upperModel]) {
    return { make: 'Nikon', model: NIKON_MODEL_MAP[upperModel] };
  }

  // Generic Nikon prettification
  if (/nikon/i.test(makeClean) || /nikon/i.test(modelClean)) {
    let pretty = modelClean
      .replace(/^NIKON\s+CORPORATION\s*/i, '')
      .replace(/^NIKON\s*/i, 'Nikon ')
      .replace(/_2\b/, ' II')
      .replace(/_3\b/, ' III')
      .replace(/\bZ\s+(\d)/, 'Z$1')
      .replace(/\bZ\s+f\b/i, 'Zf')
      .replace(/\bZ\s+fc\b/i, 'Zfc')
      .trim();
    if (!pretty.toLowerCase().startsWith('nikon')) {
      pretty = `Nikon ${pretty}`;
    }
    return { make: 'Nikon', model: pretty };
  }

  // Generic vivo prettification
  if (/vivo/i.test(makeClean) || /vivo/i.test(modelClean)) {
    const pretty = modelClean.toLowerCase().startsWith('vivo')
      ? modelClean.replace(/^vivo/i, 'vivo')
      : `vivo ${modelClean}`;
    return { make: 'vivo', model: pretty.trim() };
  }

  // Clean duplicated make in model
  const shortMake = makeClean
    .replace(/\s*(CORPORATION|INC\.?|CO\.,?\s*LTD\.?|IMAGING|ELECTRONICS)\s*/gi, '')
    .trim();
  if (shortMake && modelClean && !modelClean.toLowerCase().startsWith(shortMake.toLowerCase())) {
    modelClean = `${shortMake} ${modelClean}`;
  }

  return { make: shortMake || makeClean, model: modelClean };
}

export function normalizeLensModel(lensRaw?: string, make?: string): string {
  if (!lensRaw) return '';
  let lens = lensRaw.trim();

  // Remove redundant prefixes or weird null bytes
  lens = lens.replace(/\0/g, '').trim();

  // Clean Nikon lens formatting
  if (/nikkor/i.test(lens)) {
    lens = lens
      .replace(/\s+VR\b/g, ' VR')
      .replace(/f\/(\d+(?:\.\d+)?)-(\d+(?:\.\d+)?)/i, 'f/$1-$2')
      .replace(/\s{2,}/g, ' ');
  }

  // For vivo phones, EXIF LensModel is sometimes ugly like "vivo V2415A back camera 6.92mm f/1.57"
  if (/vivo/i.test(make || '') || /V2415|vivo/i.test(lens)) {
    if (/back camera|rear camera/i.test(lens)) {
      return 'ZEISS Vario-Tessar';
    }
  }

  return lens;
}

export function formatShutterSpeed(exposureTime?: number): string {
  if (!exposureTime || !Number.isFinite(exposureTime) || exposureTime <= 0) return '';
  if (exposureTime >= 1) {
    const rounded = exposureTime % 1 === 0 ? exposureTime.toFixed(0) : exposureTime.toFixed(1);
    return `${rounded}s`;
  }
  const denom = Math.round(1 / exposureTime);
  if (denom <= 1) return '1s';
  return `1/${denom}s`;
}

export function formatAperture(fNumber?: number): string {
  if (!fNumber || !Number.isFinite(fNumber) || fNumber <= 0) return '';
  const rounded = Math.round(fNumber * 10) / 10;
  return `f/${rounded % 1 === 0 ? rounded.toFixed(1) : rounded}`;
}

export function formatFocalLength(fl?: number): string {
  if (!fl || !Number.isFinite(fl) || fl <= 0) return '';
  const rounded = fl < 10 ? Math.round(fl * 10) / 10 : Math.round(fl);
  return `${rounded}mm`;
}

export function formatExposureBias(ev?: number): string {
  if (ev === undefined || ev === null || !Number.isFinite(ev)) return '';
  const rounded = Math.round(ev * 10) / 10;
  if (rounded === 0) return '0.0 EV';
  return `${rounded > 0 ? '+' : ''}${rounded.toFixed(1)} EV`;
}

export function formatDateValue(rawDate: Date | null | undefined, fallback: string, format: DateFormat): string {
  if (!rawDate || Number.isNaN(rawDate.getTime())) {
    return fallback;
  }
  const y = rawDate.getFullYear();
  const m = String(rawDate.getMonth() + 1).padStart(2, '0');
  const d = String(rawDate.getDate()).padStart(2, '0');
  const hh = String(rawDate.getHours()).padStart(2, '0');
  const mm = String(rawDate.getMinutes()).padStart(2, '0');

  if (format === 'dot') return `${y}.${m}.${d}`;
  if (format === 'dash-time') return `${y}-${m}-${d} ${hh}:${mm}`;

  const months = ['JAN', 'FEB', 'MAR', 'APR', 'MAY', 'JUN', 'JUL', 'AUG', 'SEP', 'OCT', 'NOV', 'DEC'];
  return `${months[rawDate.getMonth()]} ${d}, ${y}`;
}

export function detectBrandLogo(make: string, model: string, lens: string): LogoId {
  const combined = `${make} ${model} ${lens}`.toLowerCase();
  if (combined.includes('nikon')) {
    if (/\bz\s?\d|\bzf\b|\bzfc\b|nikkor z/i.test(combined)) {
      return 'nikon-z';
    }
    return 'nikon-classic';
  }
  if (combined.includes('vivo') || combined.includes('v2415') || combined.includes('v2405')) {
    return 'zeiss';
  }
  if (combined.includes('zeiss')) return 'zeiss-tstar';
  if (combined.includes('leica')) return 'leica';
  if (combined.includes('sony') || combined.includes('ilce')) return 'sony';
  if (combined.includes('canon') || combined.includes('eos')) return 'canon';
  if (combined.includes('fuji')) return 'fujifilm';
  if (combined.includes('hasselblad')) return 'hasselblad';
  if (combined.includes('ricoh') || /\bgr\s?(iii|ii|3)/i.test(combined)) return 'ricoh';
  if (combined.includes('apple') || combined.includes('iphone')) return 'apple';
  return 'none';
}

export async function parsePhotoExif(file: File): Promise<{
  exif: ExifData;
  detectedLogoId: LogoId;
}> {
  let raw: Record<string, unknown> | null = null;
  try {
    raw = (await exifr.parse(file, {
      tiff: true,
      exif: true,
      xmp: true,
      gps: false,
      translateValues: false,
    })) as Record<string, unknown> | null;
  } catch {
    raw = null;
  }

  const makeRaw = typeof raw?.Make === 'string' ? raw.Make : '';
  const modelRaw = typeof raw?.Model === 'string' ? raw.Model : '';
  const lensRaw =
    typeof raw?.LensModel === 'string'
      ? raw.LensModel
      : typeof raw?.Lens === 'string'
        ? raw.Lens
        : '';

  const { make, model } = normalizeCameraModel(makeRaw, modelRaw);
  const lens = normalizeLensModel(lensRaw, make);

  const flActual = typeof raw?.FocalLength === 'number' ? raw.FocalLength : undefined;
  const fl35 =
    typeof raw?.FocalLengthIn35mmFormat === 'number'
      ? raw.FocalLengthIn35mmFormat
      : typeof raw?.FocalLengthIn35mmFilm === 'number'
        ? raw.FocalLengthIn35mmFilm
        : undefined;

  const fNumber = typeof raw?.FNumber === 'number' ? raw.FNumber : undefined;
  const expTime = typeof raw?.ExposureTime === 'number' ? raw.ExposureTime : undefined;
  const isoVal =
    typeof raw?.ISO === 'number'
      ? raw.ISO
      : typeof raw?.ISOSpeedRatings === 'number'
        ? raw.ISOSpeedRatings
        : Array.isArray(raw?.ISO) && typeof raw.ISO[0] === 'number'
          ? (raw.ISO[0] as number)
          : undefined;

  const evVal = typeof raw?.ExposureCompensation === 'number' ? raw.ExposureCompensation : undefined;

  let rawDate: Date | null = null;
  const dateSource = raw?.DateTimeOriginal ?? raw?.CreateDate ?? raw?.ModifyDate;
  if (dateSource instanceof Date && !Number.isNaN(dateSource.getTime())) {
    rawDate = dateSource;
  } else if (typeof dateSource === 'string') {
    const normalized = dateSource.replace(/^(\d{4}):(\d{2}):(\d{2})/, '$1-$2-$3');
    const parsed = new Date(normalized);
    if (!Number.isNaN(parsed.getTime())) rawDate = parsed;
  }

  const detectedLogoId = detectBrandLogo(make, model, lens);

  const exif: ExifData = {
    make,
    model,
    lens,
    focalLength: formatFocalLength(flActual),
    focalLength35mm: formatFocalLength(fl35),
    aperture: formatAperture(fNumber),
    shutterSpeed: formatShutterSpeed(expTime),
    iso: isoVal ? `ISO ${Math.round(isoVal)}` : '',
    exposureBias: formatExposureBias(evVal),
    dateTaken: rawDate ? formatDateValue(rawDate, '', 'dot') : '',
    rawDate,
    customTitle: '',
    customSubtitle: '',
  };

  return { exif, detectedLogoId };
}
