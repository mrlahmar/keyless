// The project website, published by .github/workflows/pages.yml at
// https://mrlahmar.github.io/keyless/. The apt repository lives next to it in /apt.
import { defineConfig } from 'astro/config';

export default defineConfig({
  site: 'https://mrlahmar.github.io',
  base: '/keyless',
  trailingSlash: 'ignore',
});
