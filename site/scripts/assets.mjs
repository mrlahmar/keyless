// Copies the files the site shares with the rest of the repo into public/, so they are
// kept once: the fonts and icon (assets/), the demo GIFs and the app screenshots (docs/).
// Software centers load the screenshots from /screenshots (packaging/linux/*.metainfo.xml).
import { cpSync, mkdirSync, readdirSync, rmSync } from 'node:fs';

const repo = new URL('../../', import.meta.url);
const pub = new URL('../public/', import.meta.url);

rmSync(pub, { recursive: true, force: true });
mkdirSync(new URL('fonts/', pub), { recursive: true });
for (const f of readdirSync(new URL('assets/fonts/', repo))) {
  if (f.endsWith('.ttf') || f.startsWith('OFL-')) cpSync(new URL(`assets/fonts/${f}`, repo), new URL(`fonts/${f}`, pub));
}
cpSync(new URL('assets/keyless.svg', repo), new URL('keyless.svg', pub));
for (const f of ['demo-light.gif', 'demo-dark.gif']) cpSync(new URL(`docs/${f}`, repo), new URL(f, pub));
cpSync(new URL('docs/screenshots/', repo), new URL('screenshots/', pub), { recursive: true });
