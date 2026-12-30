import { execFileSync } from 'node:child_process';
import fs from 'node:fs';
import path from 'node:path';
import { pathToFileURL } from 'node:url';

// Aurora falls back to `aurora.exe --mcp` when aurora-mcp.exe is missing, so an
// installer without it would seem to work. Tauri does not list it in its log.
export const requiredPrograms = ['aurora.exe', 'aurora-mcp.exe'];

/** Required programs absent from the install folder in a `7z l -ba -slt` listing. */
export function missingPrograms(listing, required = requiredPrograms) {
  const installed = new Set([...listing.matchAll(/^Path = (.+?)\r?$/gm)].map(match => match[1].toLowerCase()));
  return required.filter(program => !installed.has(program));
}

export function findInstaller(bundleRoot, version) {
  const directory = path.join(bundleRoot, 'nsis');
  const installers = fs.readdirSync(directory).filter(name => name.includes(`_${version}_`) && name.endsWith('.exe'));
  if (installers.length !== 1) throw new Error(`Expected exactly one ${version} installer in ${directory}, found ${installers.length}`);
  return path.join(directory, installers[0]);
}

if (process.argv[1] && import.meta.url === pathToFileURL(path.resolve(process.argv[1])).href) {
  const [, , version, bundleRoot] = process.argv;
  if (!version || !bundleRoot) throw new Error('Usage: check-installer-programs.mjs <version> <bundle folder>');
  const installer = findInstaller(bundleRoot, version);
  const bundled = path.join(process.env.ProgramFiles ?? '', '7-Zip', '7z.exe');
  const listing = execFileSync(fs.existsSync(bundled) ? bundled : '7z', ['l', '-ba', '-slt', installer], { encoding: 'utf8' });
  const missing = missingPrograms(listing);
  if (missing.length > 0) throw new Error(`${path.basename(installer)} does not install ${missing.join(', ')}`);
  console.log(`${path.basename(installer)} installs ${requiredPrograms.join(' and ')}.`);
}
