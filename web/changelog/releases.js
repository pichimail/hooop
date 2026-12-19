const repo = 'https://api.github.com/repos/pichimail/hooop/releases';
const status = document.querySelector('#release-status');
const latest = document.querySelector('#latest-label');
const list = document.querySelector('#builds');
function node(tag, text, cls) {
  const e = document.createElement(tag);
  if (text) e.textContent = text;
  if (cls) e.className = cls;
  return e;
}
const expected = ['Hooop-Universal-macOS-Intel-AppleSilicon.dmg','Hooop-Universal-Windows.exe','Hooop-Universal-Windows-complete.zip','SHA256SUMS.txt'];
async function request(url) {
  const response = await fetch(url, {cache:'no-store', headers:{Accept:'application/vnd.github+json'}});
  if (!response.ok) throw new Error('Release feed unavailable');
  return response.json();
}
async function load() {
  try {
    const [current, releases] = await Promise.all([request(repo+'/latest'), request(repo+'?per_page=100')]);
    if (!current.tag_name || !expected.every(name => current.assets?.some(a => a.name === name))) throw new Error('Incomplete release');
    latest.textContent = current.name || current.tag_name;
    const builds = releases.filter(r => !r.draft && /^desktop-v\d+\.\d+\.\d+-[a-f0-9]{7,40}$/.test(r.tag_name));
    for (const r of builds) {
      const article = node('article', '', 'release-entry');
      const meta = node('div', '', 'release-meta');
      const link = node('a', r.tag_name);
      link.href = 'https://github.com/pichimail/hooop/releases/tag/'+encodeURIComponent(r.tag_name);
      meta.append(node('h3', r.tag_name.match(/desktop-v([^\-]+)/)[1]));
      const date = new Date(r.published_at);
      if (!Number.isNaN(date.valueOf())) meta.append(node('time', date.toLocaleDateString(undefined,{day:'numeric',month:'short',year:'numeric'})));
      meta.append(link);
      const detail = node('div');
      detail.append(node('h4', r.name || 'Desktop build'), node('p', r.body || 'See release for details.', 'release-body'));
      article.append(meta, detail); list.append(article);
    }
    status.textContent = builds.length ? '' : 'No desktop builds are listed yet.';
  } catch {
    status.textContent = 'The live release history is temporarily unavailable. Use the GitHub release list for the latest changes.';
    latest.textContent = 'Latest published files';
  }
}
load();
