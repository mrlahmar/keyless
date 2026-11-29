// Download button images for the README (/buttons/windows.svg, /buttons/linux.svg). They
// show the current version and size, so the README never needs editing after a release.
// Images in a README can't load web fonts, so the text uses system fonts.
import type { APIRoute } from 'astro';
import * as logos from '../../logos';
import { files, version } from '../../release';

export function getStaticPaths() {
  return [{ params: { name: 'windows' } }, { params: { name: 'linux' } }];
}

const FONT = "-apple-system, 'Segoe UI', 'Helvetica Neue', Arial, sans-serif";

function button(o: { label: string; detail: string; logo: string; bg: string; fg: string; sub: string; border?: string }) {
  const width = 300, height = 56;
  return `<svg xmlns="http://www.w3.org/2000/svg" width="${width}" height="${height}" viewBox="0 0 ${width} ${height}" role="img" aria-label="${o.label}">
  <title>${o.label}</title>
  <rect x=".5" y=".5" width="${width - 1}" height="${height - 1}" rx="12" fill="${o.bg}"${o.border ? ` stroke="${o.border}"` : ''}/>
  <g transform="translate(18 16) scale(1)" fill="${o.fg}"><path d="${o.logo}"/></g>
  <text x="54" y="26" font-family="${FONT}" font-size="16" font-weight="700" fill="${o.fg}">${o.label}</text>
  <text x="54" y="44" font-family="${FONT}" font-size="12" fill="${o.sub}">${o.detail}</text>
</svg>`;
}

export const GET: APIRoute = ({ params }) => {
  const svg = params.name === 'windows'
    ? button({
      label: 'Download for Windows',
      detail: `v${version} · Windows 10, 11${files.windows.size ? ` · ${files.windows.size}` : ''}`,
      logo: logos.windows, bg: '#ff4f12', fg: '#121212', sub: '#3b1406',
    })
    : button({
      label: 'Download for Linux',
      detail: `v${version} · .deb, Debian and Ubuntu${files.deb.size ? ` · ${files.deb.size}` : ''}`,
      logo: logos.linux, bg: '#17181a', fg: '#eceef0', sub: '#9fa3a9', border: '#44474d',
    });
  return new Response(svg, { headers: { 'Content-Type': 'image/svg+xml' } });
};
