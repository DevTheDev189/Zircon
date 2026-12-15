import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { defineConfig } from 'vite';
import vue from '@vitejs/plugin-vue';

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const sharedUiSrc = path.resolve(__dirname, '../../../shared/ui/src');
const sharedDir = path.resolve(__dirname, '../../../shared');
const apiTarget = process.env.VITE_API_TARGET || 'http://127.0.0.1:8080';

export default defineConfig({
  plugins: [vue()],
  resolve: {
    alias: {
      '@zircon/ui': sharedUiSrc,
    },
  },
  server: {
    port: 5174,
    strictPort: true,
    fs: {
      allow: [__dirname, sharedDir],
    },
    proxy: {
      '/api/console': {
        target: apiTarget,
        ws: true,
        changeOrigin: true,
      },
      '/api/instances': {
        target: apiTarget,
        ws: true,
        changeOrigin: true,
      },
      '/api': {
        target: apiTarget,
        changeOrigin: true,
      },
      '/files': {
        target: apiTarget,
        changeOrigin: true,
      },
      '/status': {
        target: apiTarget,
        changeOrigin: true,
      },
      '/bom': {
        target: apiTarget,
        changeOrigin: true,
      },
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
