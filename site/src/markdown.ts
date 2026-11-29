// Turns the repo's own Markdown (CHANGELOG.md, SECURITY.md) into HTML at build time, so
// the changelog and privacy pages update themselves. Covers what those files use:
// headings, paragraphs, bullet lists, **bold**, `code` and [links](url).
import { readFileSync } from 'node:fs';
import { resolve } from 'node:path';

const REPO_BLOB = 'https://github.com/mrlahmar/keyless/blob/main/';

/** A file from the repository root. Builds run in site/. */
export const repoFile = (name: string) => readFileSync(resolve(process.cwd(), '..', name), 'utf8').replace(/\r\n/g, '\n');

const escape = (s: string) => s.replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;');

function inline(text: string): string {
  return escape(text)
    .replace(/`([^`]+)`/g, '<code>$1</code>')
    .replace(/\*\*([^*]+)\*\*/g, '<strong>$1</strong>')
    .replace(/\[([^\]]+)\]\(([^)]+)\)/g, (_, label, url) => {
      const href = /^https?:/.test(url) ? url : REPO_BLOB + url;
      return `<a href="${href}" target="_blank" rel="noopener">${label}</a>`;
    });
}

/** Block-level Markdown. `##` becomes h2, `###` h3. */
export function render(md: string): string {
  const out: string[] = [];
  let para: string[] = [];
  let list: string[] | null = null;
  const flush = () => {
    if (para.length) out.push(`<p>${inline(para.join(' '))}</p>`);
    para = [];
    if (list) out.push(`<ul>${list.map((li) => `<li>${inline(li)}</li>`).join('')}</ul>`);
    list = null;
  };
  for (const raw of md.split('\n')) {
    const line = raw.trimEnd();
    const heading = line.match(/^(#{2,3}) (.*)$/);
    if (/^\[[^\]]+\]: /.test(line)) continue; // link definitions at the end of CHANGELOG.md
    if (heading) {
      flush();
      out.push(`<h${heading[1].length}>${inline(heading[2])}</h${heading[1].length}>`);
    } else if (/^[-*] /.test(line)) {
      if (para.length) { out.push(`<p>${inline(para.join(' '))}</p>`); para = []; }
      (list ??= []).push(line.slice(2));
    } else if (/^\s+\S/.test(line) && list) {
      list[list.length - 1] += ' ' + line.trim();
    } else if (!line.trim()) {
      flush();
    } else {
      if (list) flush();
      para.push(line.trim());
    }
  }
  flush();
  return out.join('\n');
}

export interface Release { version: string; date: string; html: string }

/** The released versions in CHANGELOG.md, newest first. "Unreleased" is left out. */
export function changelog(): Release[] {
  return repoFile('CHANGELOG.md')
    .split(/^## /m)
    .slice(1)
    .map((section) => {
      const [head, ...body] = section.split('\n');
      const match = head.match(/^\[([^\]]+)\](?: - (\S+))?/);
      return match ? { version: match[1], date: match[2] ?? '', html: render(body.join('\n')) } : null;
    })
    .filter((r): r is Release => !!r && r.version !== 'Unreleased' && !!r.date);
}
