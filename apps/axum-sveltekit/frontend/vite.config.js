import { sveltekit } from '@sveltejs/kit/vite';
import { defineConfig } from 'vite';

export default defineConfig({
  plugins: [sveltekit()],
  server: {
    // During `npm run dev`, proxy API calls to the Rust backend so the browser
    // never has to deal with CORS. See ../backend/src/main.rs.
    proxy: {
      '/api': 'http://127.0.0.1:4000',
    },
  },
});
