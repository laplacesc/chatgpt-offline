// Checks docs/releases/<tag>.md against the release notes template.
// The release title is "<tag> — <publish date>", so the notes start directly with a "## " section.
// Template: https://githubstart.com/zh-Hans/guides/github-release-notes-template/
import { readFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const SECTIONS = ['重点变化', '升级', '破坏性变更', '修复', '已知问题', '贡献者'];

export function checkReleaseNotes(notes, tag) {
  const fail = (reason) => { throw new Error(`Release notes for ${tag}: ${reason}`); };
  const [preamble, ...parts] = notes.replaceAll('\r\n', '\n').trim().split(/^## /m);
  if (preamble) fail('must start with a "## " section; the version and date belong in the release title');
  const names = parts.map((part) => part.split('\n', 1)[0].trim());
  const ordered = SECTIONS.filter((name) => names.includes(name));
  if (names.length < 2 || names.at(-1) !== '贡献者' || names.join() !== ordered.join()) {
    fail(`sections must be a subset of ${SECTIONS.join(', ')}, in that order, ending with 贡献者`);
  }
  parts.forEach((part, i) => { if (!part.slice(part.split('\n', 1)[0].length).trim()) fail(`section ${names[i]} is empty`); });
}

if (process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  const tag = process.argv[2];
  if (!tag) throw new Error('Usage: check-release-notes.mjs <tag>');
  checkReleaseNotes(readFileSync(`docs/releases/${tag}.md`, 'utf8'), tag);
}
