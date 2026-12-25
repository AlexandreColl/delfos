// Writes latest.json next to the installer: what the installed versions read to know that there is a new one, where it
// is and its signature (ADR 0018). For release.yml, after a signed `pnpm tauri build`; anything missing is an error.
// Usage: node scripts/latest-json.mjs <release notes file>
import { readFileSync, writeFileSync } from 'node:fs';

const { version, plugins } = JSON.parse(readFileSync('src-tauri/tauri.conf.json', 'utf8'));
const { endpoints, pubkey } = plugins.updater;
const folder = 'target/release/bundle/nsis';
const installer = `Delfos_${version}_x64-setup.exe`;
readFileSync(`${folder}/${installer}`);
const signature = readFileSync(`${folder}/${installer}.sig`, 'utf8');

// Tauri only warns when it signs with a key that is not the one of `pubkey`, and no installed version would take that.
const keyId = (minisign) => {
  const [, line] = Buffer.from(minisign, 'base64').toString().split('\n');
  return Buffer.from(line, 'base64').subarray(2, 10).toString('hex');
};
if (keyId(signature) !== keyId(pubkey)) throw new Error('signed with a key that is not the one in tauri.conf.json');

const latest = {
  version,
  notes: readFileSync(process.argv[2], 'utf8').trim(),
  pub_date: new Date().toISOString(),
  platforms: {
    'windows-x86_64': {
      url: endpoints[0].replace('latest/download/latest.json', `download/v${version}/${installer}`),
      signature,
    },
  },
};
writeFileSync(`${folder}/latest.json`, JSON.stringify(latest, null, 2));
