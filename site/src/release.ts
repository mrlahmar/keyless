// What the download buttons point at, read at build time: the latest GitHub release
// (version, file sizes) and the star count. Without network access, the version comes
// from Cargo.toml and sizes and stars are left out.
import { readFileSync } from 'node:fs';
import { resolve } from 'node:path';

const REPO = 'mrlahmar/keyless';
export const repoUrl = `https://github.com/${REPO}`;
export const releasesUrl = `${repoUrl}/releases`;
export const linuxGuideUrl = `${repoUrl}/blob/main/docs/LINUX.md`;
export const aptUrl = 'https://mrlahmar.github.io/keyless/apt';

async function api(path: string): Promise<any> {
  try {
    const headers: Record<string, string> = { accept: 'application/vnd.github+json', 'user-agent': 'keyless-site' };
    if (process.env.GITHUB_TOKEN) headers.authorization = `Bearer ${process.env.GITHUB_TOKEN}`;
    const response = await fetch(`https://api.github.com/repos/${REPO}${path}`, { headers });
    return response.ok ? await response.json() : null;
  } catch {
    return null;
  }
}

const [latest, repo] = await Promise.all([api('/releases/latest'), api('')]);
// Builds run in site/ (npm run build), so the workspace manifest is one level up.
const cargo = readFileSync(resolve(process.cwd(), '..', 'Cargo.toml'), 'utf8');

export const version: string = latest?.tag_name?.replace(/^v/, '') ?? cargo.match(/^version = "(.+)"/m)![1];
export const stars: number | null = repo?.stargazers_count ?? null;

function file(name: string) {
  const asset = latest?.assets?.find((a: any) => a.name === name);
  return {
    name,
    url: `${releasesUrl}/download/v${version}/${name}`,
    size: asset ? `${(asset.size / 1048576).toFixed(1)} MB` : null,
  };
}

export const files = {
  windows: file(`Keyless-Setup-${version}-x64.exe`),
  zip: file(`Keyless-${version}-x64-portable.zip`),
  deb: file(`keyless_${version}_amd64.deb`),
  appimage: file(`Keyless-${version}-x86_64.AppImage`),
};

// Commands for the download page, in short lines so they never need a sideways scroll.
// The same setup as docs/LINUX.md.
export const aptKey = `sudo wget -qO /usr/share/keyrings/keyless.asc \\
  ${aptUrl}/keyless.asc`;
export const aptSource = `sudo tee /etc/apt/sources.list.d/keyless.sources >/dev/null <<'EOF'
Types: deb
URIs: ${aptUrl}
Suites: stable
Components: main
Signed-By: /usr/share/keyrings/keyless.asc
EOF`;
export const aptInstall = 'sudo apt update && sudo apt install keyless';
export const debInstall = `sudo apt install ./${files.deb.name}`;
export const udevRule = `sudo wget -qO /etc/udev/rules.d/70-keyless.rules \\
  ${repoUrl}/raw/main/packaging/linux/70-keyless.rules
echo uinput | sudo tee /etc/modules-load.d/keyless.conf >/dev/null
sudo modprobe uinput
sudo udevadm control --reload-rules
sudo udevadm trigger --subsystem-match=input --subsystem-match=misc`;
export const appimageRun = `chmod +x ${files.appimage.name}
./${files.appimage.name}`;
