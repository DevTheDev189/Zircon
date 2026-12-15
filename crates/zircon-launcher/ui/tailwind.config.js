import zirconPreset from '../../../shared/ui/tailwind.preset.js';

/** @type {import('tailwindcss').Config} */
export default {
  presets: [zirconPreset],
  content: [
    './index.html',
    './src/**/*.{vue,js,ts}',
    '../../../shared/ui/src/**/*.{vue,ts,js}',
  ],
  theme: {
    extend: {
      colors: {
        muted: '#8b949e',
        text: '#c9d1d9',
      },
      fontFamily: {
        sans: ['"Segoe UI"', 'system-ui', '-apple-system', 'sans-serif'],
      },
    },
  },
  plugins: [],
};
