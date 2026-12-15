import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { defineConfig } from 'vite';
import vue from '@vitejs/plugin-vue';

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const sharedUiSrc = path.resolve(__dirname, '../../../shared/ui/src');
const sharedDir = path.resolve(__dirname, '../../../shared');

// Tauri expects a fixed dev server port (matches tauri.conf.json devUrl).
export default defineConfig({
  plugins: [vue()],
  resolve: {
    alias: {
      '@zircon/ui': sharedUiSrc,
    },
  },
  clearScreen: false,
  server: {
    port: 1420,
    strictPort: true,
    fs: {
      allow: [__dirname, sharedDir],
    },
    watch: {
      ignored: ['**/src-tauri/**'],
    },
  },
  build: {
    target: 'es2021',
    outDir: 'dist',
    emptyOutDir: true,
    chunkSizeWarningLimit: 600,
    rollupOptions: {
      output: {
        manualChunks(id) {
          if (id.includes('node_modules')) {
            if (id.includes('three') || id.includes('skinview3d')) {
              return 'vendor-three';
            }
            if (id.includes('@tauri-apps')) {
              return 'vendor-tauri';
            }
            if (id.includes('vue')) {
              return 'vendor-vue';
            }
            return 'vendor-common';
          }
        },
      },
    },
  },
});
