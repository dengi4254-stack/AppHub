import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { svelte } from '@sveltejs/vite-plugin-svelte';
import { defineConfig, type Plugin } from 'vitest/config';

const catalogPath = fileURLToPath(new URL('./catalog/apps.json', import.meta.url));
const packagesPath = fileURLToPath(new URL('./catalog/packages.json', import.meta.url));

const CATALOG_ASSETS = [
  { url: '/catalog/apps.json', file: catalogPath, bundleName: 'catalog/apps.json' },
  { url: '/catalog/packages.json', file: packagesPath, bundleName: 'catalog/packages.json' },
];

/**
 * Отдаёт черновик каталога и индекс пакетов как отдельные файлы данных (не код UI).
 * В Tauri их читает Rust (`get_catalog_meta`, `load_index`); этот плагин нужен
 * для браузерного предпросмотра (`npm run dev` / `npm run preview`).
 */
function catalogAsset(): Plugin {
  return {
    name: 'apphub-catalog-asset',
    configureServer(server) {
      server.middlewares.use((req, res, next) => {
        const path = (req.url ?? '').split('?')[0];
        const asset = CATALOG_ASSETS.find((item) => item.url === path);
        if (!asset) {
          next();
          return;
        }
        try {
          const body = readFileSync(asset.file);
          res.statusCode = 200;
          res.setHeader('Content-Type', 'application/json; charset=utf-8');
          res.setHeader('Cache-Control', 'no-store');
          res.end(body);
        } catch (error) {
          res.statusCode = 500;
          res.setHeader('Content-Type', 'text/plain; charset=utf-8');
          res.end(`Не удалось прочитать ${asset.bundleName}: ${String(error)}`);
        }
      });
    },
    generateBundle() {
      for (const asset of CATALOG_ASSETS) {
        this.emitFile({
          type: 'asset',
          fileName: asset.bundleName,
          source: readFileSync(asset.file),
        });
      }
    },
  };
}

export default defineConfig({
  plugins: [svelte(), catalogAsset()],
  clearScreen: false,
  server: {
    port: 1420,
    strictPort: true,
    watch: {
      ignored: ['**/src-tauri/**', '**/.tools/**', '**/Rust_Windows_10_11_Catalog_Edition_2/**'],
    },
  },
  preview: {
    port: 4173,
    strictPort: true,
  },
  build: {
    target: 'es2022',
    sourcemap: false,
  },
  test: {
    environment: 'node',
    include: ['src/**/*.test.ts'],
  },
});
