// Checks docs/releases/<tag>.md against the release notes template and prints the release title.
// Template: https://githubstart.com/zh-Hans/guides/github-release-notes-template/
import { readFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const SECTIONS = ['重点变化', '升级', '破坏性变更', '修复', '已知问题', '贡献者'];

export function releaseTitle(notes, tag) {
  const fail = (reason) => { throw new Error(`Release notes for ${tag}: ${reason}`); };
  const [heading, ...parts] = notes.replaceAll('\r\n', '\n').trim().split(/^## /m);
  const title = heading.trim().replace(/^# /, '');
  if (!heading.startsWith('# ') || !title.startsWith(`${tag} — `) || !/^\d{4}-\d{2}-\d{2}$/.test(title.slice(tag.length + 3))) {
    fail(`must start with "# ${tag} — YYYY-MM-DD" followed directly by the sections`);
  }
  const names = parts.map((part) => part.split('\n', 1)[0].trim());
  const ordered = SECTIONS.filter((name) => names.includes(name));
  if (names.length < 2 || names.at(-1) !== '贡献者' || names.join() !== ordered.join()) {
    fail(`sections must be a subset of ${SECTIONS.join(', ')}, in that order, ending with 贡献者`);
  }
  parts.forEach((part, i) => { if (!part.slice(part.split('\n', 1)[0].length).trim()) fail(`section ${names[i]} is empty`); });
  return title;
}

if (process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  const tag = process.argv[2];
  if (!tag) throw new Error('Usage: check-release-notes.mjs <tag>');
  console.log(releaseTitle(readFileSync(`docs/releases/${tag}.md`, 'utf8'), tag));
}
