const form = document.querySelector('form');
const query = document.querySelector('#query');
const status = document.querySelector('#status');
const results = document.querySelector('#results');
const normalize = text => text.toLowerCase().normalize('NFD').replace(/\p{M}/gu, '').replaceAll('đ', 'd');
const pages = DOCS.map(([url, title, heading, text]) => ({url, title, heading, text,
  label: normalize(title + ' ' + heading), body: normalize(text)}));
function search() {
  const terms = normalize(query.value).trim().split(/\s+/).filter(Boolean);
  results.replaceChildren();
  if (!terms.length) { status.textContent = 'Nhập việc bạn muốn làm hoặc mã lỗi.'; return; }
  const phrase = terms.join(' ');
  const matches = pages.map(page => {
    const phraseBonus = page.label.includes(phrase) ? 12 : page.body.includes(phrase) ? 8 : 0;
    const rank = terms.reduce((score, term) =>
      page.label.includes(term) ? score + 3 : page.body.includes(term) ? score + 1 : -Infinity,
      phraseBonus);
    return {page, rank};
  }).filter(match => Number.isFinite(match.rank)).sort((a, b) => b.rank - a.rank);
  status.textContent = matches.length
    ? 'Đoạn phù hợp: ' + matches.length + (matches.length > 20 ? ' · hiển thị 20 đoạn đầu' : '')
    : 'Không tìm thấy. Thử bớt từ hoặc dùng tên trên màn hình.';
  for (const {page} of matches.slice(0, 20)) {
    const item = document.createElement('li');
    const link = document.createElement('a');
    link.href = page.url;
    link.textContent = page.heading ? page.title + ' / ' + page.heading : page.title;
    const snippet = document.createElement('p');
    const phraseIndex = page.body.indexOf(phrase);
    const offset = Math.max(0, (phraseIndex >= 0 ? phraseIndex : page.body.indexOf(terms[0])) - 40);
    snippet.textContent = (offset ? '…' : '') + page.text.slice(offset, offset + 150) + (page.text.length > offset + 150 ? '…' : '');
    item.append(link, snippet);
    results.append(item);
  }
}
form.addEventListener('submit', event => {
  event.preventDefault();
  const url = new URL(location.href);
  url.searchParams.set('q', query.value.trim());
  history.replaceState(null, '', url);
  search();
});
const initialQuery = new URLSearchParams(location.search).get('q');
if (!query.value && initialQuery !== null) query.value = initialQuery;
search();
