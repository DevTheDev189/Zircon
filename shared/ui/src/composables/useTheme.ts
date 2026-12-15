import { computed, ref, watch } from 'vue';

export type BackgroundEngine = 'waves' | 'orbs' | 'shapes' | 'voxel-wave' | 'static';
export type SurfacePresetId = 'deep-void' | 'oled-black' | 'carbon-slate';

export interface AccentPreset {
  id: string;
  name: string;
  hex: string;
}

export interface SurfacePreset {
  id: SurfacePresetId;
  name: string;
  isLight?: boolean;
  bg: string;
  bgRgb: string;
  sidebar: string;
  sidebarRgb: string;
  card: string;
  cardRgb: string;
  well: string;
  wellRgb: string;
  border: string;
  borderRgb: string;
  btnSecondary: string;
  btnSecondaryRgb: string;
}

export interface ZirconThemeConfig {
  accentId: string;
  customAccentHex: string;
  surfaceId: SurfacePresetId;
  backgroundEngine: BackgroundEngine;
  glassTint: number;
  glassBlur: number;
  reduceMotion: boolean;
  highContrast: boolean;
}

export const ACCENT_PRESETS: AccentPreset[] = [
  { id: 'zircon-cyan', name: 'Zircon Cyan', hex: '#47d2c9' },
  { id: 'amethyst-purple', name: 'Amethyst Purple', hex: '#a855f7' },
  { id: 'diamond-blue', name: 'Diamond Blue', hex: '#38bdf8' },
  { id: 'emerald-green', name: 'Emerald Green', hex: '#22c55e' },
  { id: 'blaze-amber', name: 'Blaze Amber', hex: '#f59e0b' },
  { id: 'redstone-crimson', name: 'Redstone Crimson', hex: '#ef4444' },
  { id: 'obsidian-slate', name: 'Obsidian Slate', hex: '#94a3b8' },
];

export const SURFACE_PRESETS: SurfacePreset[] = [
  {
    id: 'deep-void',
    name: 'Zircon Deep Void',
    bg: '#070b0f',
    bgRgb: '7 11 15',
    sidebar: '#0a0f14',
    sidebarRgb: '10 15 20',
    card: '#0e1622',
    cardRgb: '14 22 34',
    well: '#070b10',
    wellRgb: '7 11 16',
    border: '#263545',
    borderRgb: '38 53 69',
    btnSecondary: '#1c2530',
    btnSecondaryRgb: '28 37 48',
  },
  {
    id: 'oled-black',
    name: 'OLED Pure Black',
    bg: '#000000',
    bgRgb: '0 0 0',
    sidebar: '#050505',
    sidebarRgb: '5 5 5',
    card: '#0d0d0d',
    cardRgb: '13 13 13',
    well: '#050505',
    wellRgb: '5 5 5',
    border: '#222222',
    borderRgb: '34 34 34',
    btnSecondary: '#141414',
    btnSecondaryRgb: '20 20 20',
  },
  {
    id: 'carbon-slate',
    name: 'Carbon Slate',
    bg: '#0b0f19',
    bgRgb: '11 15 25',
    sidebar: '#111827',
    sidebarRgb: '17 24 39',
    card: '#1a2335',
    cardRgb: '26 35 53',
    well: '#0f172a',
    wellRgb: '15 23 42',
    border: '#334155',
    borderRgb: '51 65 85',
    btnSecondary: '#283548',
    btnSecondaryRgb: '40 53 72',
  },
];

/* ---- Color & Contrast Helpers (adapted from DexPad useTheme.ts) ---- */

function parseHex(hex: string): [number, number, number] {
  const clean = hex.replace('#', '').trim();
  if (clean.length === 3) {
    return [
      parseInt(clean[0] + clean[0], 16) || 71,
      parseInt(clean[1] + clean[1], 16) || 210,
      parseInt(clean[2] + clean[2], 16) || 201,
    ];
  }
  if (clean.length >= 6) {
    return [
      parseInt(clean.slice(0, 2), 16) || 71,
      parseInt(clean.slice(2, 4), 16) || 210,
      parseInt(clean.slice(4, 6), 16) || 201,
    ];
  }
  return [71, 210, 201];
}

export function hexToHsl(hex: string): { h: number; s: number; l: number } {
  const [r0, g0, b0] = parseHex(hex);
  const r = r0 / 255;
  const g = g0 / 255;
  const b = b0 / 255;
  const max = Math.max(r, g, b);
  const min = Math.min(r, g, b);
  let h = 0;
  let s = 0;
  const l = (max + min) / 2;
  if (max !== min) {
    const d = max - min;
    s = l > 0.5 ? d / (2 - max - min) : d / (max + min);
    switch (max) {
      case r:
        h = (g - b) / d + (g < b ? 6 : 0);
        break;
      case g:
        h = (b - r) / d + 2;
        break;
      case b:
        h = (r - g) / d + 4;
        break;
    }
    h /= 6;
  }
  return { h: Math.round(h * 360), s: Math.round(s * 100), l: Math.round(l * 100) };
}

export function hslToRgbTuple(h: number, s: number, l: number): [number, number, number] {
  const normH = ((h % 360) + 360) % 360;
  const normS = Math.max(0, Math.min(100, s)) / 100;
  const normL = Math.max(0, Math.min(100, l)) / 100;
  const c = (1 - Math.abs(2 * normL - 1)) * normS;
  const x = c * (1 - Math.abs(((normH / 60) % 2) - 1));
  const m = normL - c / 2;
  let r1 = 0;
  let g1 = 0;
  let b1 = 0;
  if (normH < 60) [r1, g1, b1] = [c, x, 0];
  else if (normH < 120) [r1, g1, b1] = [x, c, 0];
  else if (normH < 180) [r1, g1, b1] = [0, c, x];
  else if (normH < 240) [r1, g1, b1] = [0, x, c];
  else if (normH < 300) [r1, g1, b1] = [x, 0, c];
  else [r1, g1, b1] = [c, 0, x];
  return [
    Math.round((r1 + m) * 255),
    Math.round((g1 + m) * 255),
    Math.round((b1 + m) * 255),
  ];
}

export function getContrastTextColor(hex: string): string {
  const [r, g, b] = parseHex(hex);
  const yiq = (r * 299 + g * 587 + b * 114) / 1000;
  return yiq >= 155 ? '#041c1a' : '#ffffff';
}

const THEME_STORAGE_KEY = 'zircon-ui-theme-v1';

const DEFAULT_THEME_CONFIG: ZirconThemeConfig = {
  accentId: 'zircon-cyan',
  customAccentHex: '#47d2c9',
  surfaceId: 'deep-void',
  backgroundEngine: 'orbs',
  glassTint: 0.14,
  glassBlur: 18,
  reduceMotion: false,
  highContrast: false,
};

function loadSavedTheme(): ZirconThemeConfig {
  if (typeof localStorage === 'undefined') return { ...DEFAULT_THEME_CONFIG };
  try {
    const raw = localStorage.getItem(THEME_STORAGE_KEY);
    if (!raw) return { ...DEFAULT_THEME_CONFIG };
    const parsed = JSON.parse(raw) as Partial<ZirconThemeConfig>;
    return { ...DEFAULT_THEME_CONFIG, ...parsed };
  } catch {
    return { ...DEFAULT_THEME_CONFIG };
  }
}

function saveTheme(cfg: ZirconThemeConfig) {
  if (typeof localStorage === 'undefined') return;
  try {
    localStorage.setItem(THEME_STORAGE_KEY, JSON.stringify(cfg));
  } catch {
    /* ignore storage quota / private mode errors */
  }
}

const state = ref<ZirconThemeConfig>(loadSavedTheme());
let watcherInitialized = false;

export function useTheme() {
  const activeHex = computed(() => {
    if (state.value.accentId === 'custom') return state.value.customAccentHex;
    return ACCENT_PRESETS.find((p) => p.id === state.value.accentId)?.hex ?? '#47d2c9';
  });

  const activeSurface = computed(
    () => SURFACE_PRESETS.find((s) => s.id === state.value.surfaceId) ?? SURFACE_PRESETS[0]
  );

  function applyThemeToDOM() {
    if (typeof document === 'undefined') return;
    const root = document.documentElement;
    const hex = activeHex.value;
    const [r, g, b] = parseHex(hex);
    const hsl = hexToHsl(hex);

    const bright = hslToRgbTuple(hsl.h, Math.min(100, hsl.s + 6), Math.min(82, hsl.l + 10));
    const deep = hslToRgbTuple(hsl.h, hsl.s, Math.max(28, hsl.l - 12));
    const skew1 = hslToRgbTuple(hsl.h + 24, Math.min(95, hsl.s + 8), Math.min(72, hsl.l + 6));
    const skew2 = hslToRgbTuple(hsl.h - 28, Math.min(92, hsl.s + 5), Math.max(46, hsl.l - 6));
    const skewDeep = hslToRgbTuple(hsl.h + 10, hsl.s, Math.max(22, hsl.l - 22));
    const ink = getContrastTextColor(hex);
    const [ir, ig, ib] = parseHex(ink);

    root.style.setProperty('--color-accent', hex);
    root.style.setProperty('--color-accent-rgb', `${r} ${g} ${b}`);
    root.style.setProperty('--color-accent-comma', `${r}, ${g}, ${b}`);
    root.style.setProperty('--color-accent-bright', `rgb(${bright.join(', ')})`);
    root.style.setProperty('--color-accent-bright-rgb', bright.join(' '));
    root.style.setProperty('--color-accent-deep', `rgb(${deep.join(', ')})`);
    root.style.setProperty('--color-accent-deep-rgb', deep.join(' '));
    root.style.setProperty('--color-accent-ink', ink);
    root.style.setProperty('--color-accent-ink-rgb', `${ir} ${ig} ${ib}`);
    root.style.setProperty('--color-accent-glow', `rgba(${r}, ${g}, ${b}, 0.35)`);
    root.style.setProperty('--color-accent-glow-strong', `rgba(${r}, ${g}, ${b}, 0.55)`);
    root.style.setProperty('--color-accent-border', `rgba(${r}, ${g}, ${b}, 0.48)`);
    root.style.setProperty('--color-accent-focus', `rgba(${r}, ${g}, ${b}, 0.25)`);

    root.style.setProperty('--accent-skew-1', `rgb(${skew1.join(', ')})`);
    root.style.setProperty('--accent-skew-1-rgb', skew1.join(', '));
    root.style.setProperty('--accent-skew-2', `rgb(${skew2.join(', ')})`);
    root.style.setProperty('--accent-skew-2-rgb', skew2.join(', '));
    root.style.setProperty('--accent-skew-deep', `rgb(${skewDeep.join(', ')})`);

    const surf = activeSurface.value;
    root.classList.remove('theme-light');
    root.classList.toggle('reduce-motion', state.value.reduceMotion);
    root.classList.toggle('high-contrast', state.value.highContrast);

    root.style.setProperty('--color-bg', surf.bg);
    root.style.setProperty('--color-bg-rgb', surf.bgRgb);
    root.style.setProperty('--color-sidebar', surf.sidebar);
    root.style.setProperty('--color-sidebar-rgb', surf.sidebarRgb);
    root.style.setProperty('--color-card', surf.card);
    root.style.setProperty('--color-card-rgb', surf.cardRgb);
    root.style.setProperty('--color-well', surf.well);
    root.style.setProperty('--color-well-rgb', surf.wellRgb);
    root.style.setProperty('--color-border', surf.border);
    root.style.setProperty('--color-border-rgb', surf.borderRgb);
    root.style.setProperty('--color-btn-secondary', surf.btnSecondary);
    root.style.setProperty('--color-btn-secondary-rgb', surf.btnSecondaryRgb);

    root.style.setProperty('--glass-tint-val', String(state.value.glassTint));
    root.style.setProperty('--glass-blur-val', `${state.value.glassBlur}px`);
  }

  if (!watcherInitialized) {
    watcherInitialized = true;
    watch(state, applyThemeToDOM, { deep: true, immediate: true });
    watch(state, (cfg) => saveTheme(cfg), { deep: true });
  } else {
    applyThemeToDOM();
  }

  return {
    themeConfig: state,
    activeHex,
    activeSurface,
    applyThemeToDOM,
  };
}
