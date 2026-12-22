import { defineConfig } from 'vite';
import react from '@vitejs/plugin-react';
import { viteSingleFile } from 'vite-plugin-singlefile';
import { fileURLToPath } from 'node:url';
export default defineConfig({
  plugins: [react(), viteSingleFile()],
  resolve: { alias: { '@/components/ui/tabs': fileURLToPath(new URL('./src/tabs.tsx', import.meta.url)) } },
});
