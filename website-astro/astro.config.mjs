import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { defineConfig } from 'astro/config';
import vue from '@astrojs/vue';
import tailwind from '@astrojs/tailwind';

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const sharedUiSrc = path.resolve(__dirname, '../shared/ui/src');

export default defineConfig({
  site: 'https://zirconmc.net',
  output: 'static',
  build: {
    format: 'file',
  },
  integrations: [
    vue(),
    tailwind({
      applyBaseStyles: false,
    }),
  ],
  vite: {
    resolve: {
      alias: {
        '@zircon/ui': sharedUiSrc,
        vue: path.resolve(__dirname, 'node_modules/vue'),
      },
      dedupe: ['vue'],
    },
    server: {
      fs: {
        allow: [__dirname, path.resolve(__dirname, '../shared'), path.resolve(__dirname, '../website')],
      },
    },
  },
});
