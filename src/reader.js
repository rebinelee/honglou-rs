(() => {
  'use strict';
  const $ = id => document.getElementById(id);
  const root = document.documentElement;
  const input = $('query'), contents = $('contents');
  if ('scrollRestoration' in history) history.scrollRestoration = 'manual';
  const narrow = matchMedia('(max-width:840px)');
  const articles = Array.from(document.querySelectorAll('article'));
  const traces = new Map();
  const volumes = ['一','二','三','四','五','六','七','八','九','十','十一','十二'];
  const get = key => { try { return localStorage.getItem('stone.rs.' + key) } catch { return null } };
  const save = (key,val) => { try { localStorage.setItem('stone.rs.' + key, val) } catch {} };
  const pages = articles.map((article,i) => {
    const title = Array.from(article.querySelectorAll('h2 span'), s => s.textContent);
    const chapter = article.querySelector('.number').textContent;
    const volume = article.dataset.volume;
    const v = Math.floor(i / 10);
    const text = [title.join(''),chapter,volume,article.dataset.people,
      ...Array.from(article.querySelectorAll('.place, .story, .tracks'), el => el.textContent)].join('\n');
    for (const button of article.querySelectorAll('.thread')) {
      const key = button.textContent;
      if (!traces.has(key)) traces.set(key, []);
      traces.get(key).push([i,button.nextElementSibling.textContent]);
      button.title = '追读“' + key + '”的全部记录';
      button.addEventListener('click', () => {
        selectTab(true, key);
        openShelf(true);
        if (!narrow.matches) contents.querySelector('[aria-current]')?.focus({preventScroll:true});
      });
    }
    const panel = article.querySelector('details');
    const source = panel.querySelector('code').textContent + '\n' + panel.querySelector('.note').textContent;
    panel.addEventListener('toggle', () => {
      if (panel.open && !panel.dataset.done) {
        highlight(panel.querySelector('code'));
        panel.dataset.done = '1';
      }
    });
    return { article, title, chapter, volume, v, text, source, i };
  });
  function node(tag,text,cls) {
    const el = document.createElement(tag);
    if (text !== undefined) el.textContent = text;
    if (cls) el.className = cls;
    return el;
  }
  function highlight(code) {
    const src = code.textContent;
    const re = /"(?:[^"\\]|\\.)*"|'[^']'|\b(?:let|if|match|else|for|in|mut|as|Some|None|true|false)\b|\b\d[\d_]*\b|[\w\u4e00-\u9fff]+!?(?=\()/gu;
    const out = document.createDocumentFragment();
    let from = 0;
    for (const m of src.matchAll(re)) {
      const token = m[0];
      const cls = /^["']/.test(token) ? 'str' : /^\d/.test(token) ? 'num' :
        src[m.index + token.length] === '(' ? 'fun' : 'kw';
      out.append(src.slice(from, m.index), node('span',token,cls));
      from = m.index + token.length;
    }
    out.append(src.slice(from));
    code.replaceChildren(out);
  }
  let current = -1, byTrace = false, thread = null;
  const valid = n => Number.isInteger(n) && n >= 0 && n < pages.length;
  function entry(i, note) {
    const {title,chapter} = pages[i];
    const a = node('a',undefined,'entry');
    a.href = '#ch-' + (i+1);
    a.setAttribute('aria-label',chapter + ' ' + title.join(' '));
    if (i === current) a.setAttribute('aria-current','page');
    a.append(node('span',String(i+1).padStart(3,'0'),'digit'));
    const label = node('span');
    label.lang = 'zh-Hans';
    title.forEach(t => label.append(node('span', t)));
    if (note) label.append(node('small',note));
    a.append(label);
    return a;
  }
  function rebuild(reveal = false) {
    const term = input.value.trim();
    contents.replaceChildren();
    $('result').replaceChildren();
    if (byTrace && thread !== null) {
      const keys = traces.get(thread);
      const back = node('button','‹ 全部线索');
      back.onclick = () => { thread = null; rebuild() };
      $('result').append(back,thread + ' · ' + keys.length + ' 回');
      keys.forEach(([i, note]) => contents.append(entry(i,note)));
    } else if (byTrace) {
      const items = [...traces].filter(([name,rows]) =>
        name.includes(term) || rows.some(([,note]) => note.includes(term)));
      items.sort((a,b) => b[1].length - a[1].length);
      $('result').textContent = items.length ? items.length + ' 条线索 · 含后文情节' : '没有找到这条线索';
      for (const [key,rows] of items) {
        const btn = node('button',key,'tag');
        btn.append(node('small',rows.length + ' 回'));
        btn.onclick = () => { thread = key; rebuild(true) };
        contents.append(btn);
      }
    } else if (term) {
      const numeric = /^\d+$/.test(term);
      const hits = pages.filter(p => numeric ? p.i+1 === Number(term) : p.text.includes(term) || p.source.includes(term));
      $('result').textContent = hits.length ? '找到 ' + hits.length + ' 回' : '没有找到，试试人名或回数';
      hits.forEach(p => contents.append(entry(p.i, numeric || p.text.includes(term) ? '' : '源码与眉批')));
    } else {
      let group;
      for (const p of pages) {
        if (p.i % 10 === 0) {
          if (p.i === 80) contents.append(node('div','后四十回','division'));
          group = node('details');
          const summary = node('summary');
          summary.append(node('span', '卷' + volumes[p.v]),p.volume);
          group.open = pages[current].v === p.v;
          group.append(summary);
          contents.append(group);
        }
        group.append(entry(p.i));
      }
    }
    contents.scrollTop = 0;
    if (reveal) revealCurrent();
  }
  function revealCurrent() {
    const active = contents.querySelector('[aria-current]');
    if (!active) return;
    const r = active.getBoundingClientRect(), box = contents.getBoundingClientRect();
    if (r.bottom > box.bottom || r.top < box.top)
      contents.scrollTop += r.top - box.top - box.height * .36;
  }
  function selectTab(isTrace, key = null) {
    byTrace = isTrace;
    thread = key;
    input.value = '';
    input.placeholder = byTrace ? '查找线索或记录' : '查回数、人物、正文或代码';
    input.setAttribute('aria-label',input.placeholder);
    $('toc').setAttribute('aria-pressed',String(!byTrace));
    $('traces').setAttribute('aria-pressed',String(byTrace));
    rebuild(true);
  }
  function openShelf(open) {
    const show = open && narrow.matches;
    root.classList.toggle('open',show);
    $('veil').hidden = !show;
    $('menu').setAttribute('aria-expanded',String(show));
    $('reading').inert = show;
    if (show) { revealCurrent(); $('close').focus() }
    else if (narrow.matches && $('shelf').contains(document.activeElement)) $('menu').focus({preventScroll:true});
  }
  function openMatch(p) {
    const term = input.value.trim();
    if (!byTrace && term && !/^\d+$/.test(term) && !p.text.includes(term) && p.source.includes(term)) {
      p.article.querySelector('details').open = true;
    }
  }
  function show(i) {
    if (!valid(i)) return;
    if (current !== -1) {
      pages[current].article.classList.remove('on');
      pages[current].article.querySelector('details').open = false;
    }
    current = i;
    const p = pages[i];
    p.article.classList.add('on');
    openMatch(p);
    $('current').textContent = '卷' + volumes[p.v] + '　' + p.volume;
    $('counter').textContent = (i+1) + ' / ' + pages.length;
    $('position').textContent = p.chapter;
    $('progress').style.width = (i+1) / pages.length * 100 + '%';
    document.title = p.chapter + ' · ' + p.title.join(' ') + ' | 石头记.rs';
    for (const [link,n] of [[$('prev'),i-1],[$('next'),i+1]]) {
      if (valid(n)) { link.href = '#ch-' + (n+1); link.title = pages[n].title.join(' ') }
      else { link.removeAttribute('href'); link.removeAttribute('title') }
    }
    save('current',i);
    const top = contents.scrollTop;
    rebuild();
    if (input.value || byTrace) contents.scrollTop = top;
    revealCurrent();
    openShelf(false);
    window.scrollTo(0,0);
  }
  function go(i) {
    if (!valid(i)) return;
    if (i !== current) location.hash = 'ch-' + (i+1);
    else { openMatch(pages[i]); openShelf(false); window.scrollTo(0,0) }
  }
  const fromHash = () => Number(/^#ch-(\d+)$/.exec(location.hash)?.[1])-1;
  function resize(n) {
    n = Math.min(28,Math.max(16,n));
    $('less').disabled = n === 16;
    $('more').disabled = n === 28;
    root.style.setProperty('--size', n+'px');
    save('size',n);
    return n;
  }
  function night(on) {
    root.toggleAttribute('data-night',on);
    $('theme').setAttribute('aria-pressed',String(on));
    $('theme').querySelector('use').setAttribute('href',on ? '#sun' : '#moon');
    save('night',on);
  }
  let size = resize(Number(get('size')) || 20);
  night(get('night') === 'true');
  $('theme').onclick = () => night(!root.hasAttribute('data-night'));
  $('more').onclick = () => { size = resize(size+2) };
  $('less').onclick = () => { size = resize(size-2) };
  $('menu').onclick = () => openShelf(true);
  $('veil').onclick = $('close').onclick = () => openShelf(false);
  $('about').onclick = () => $('intro').showModal();
  $('toc').onclick = () => selectTab(false);
  $('traces').onclick = () => selectTab(true);
  input.oninput = () => { thread = null; rebuild() };
  input.onkeydown = e => {
    if (e.isComposing) return;
    if (e.key === 'Enter') {
      const first = contents.querySelector('a,button');
      if (first) { input.blur(); first.click() }
    }
  };
  contents.addEventListener('click', e => {
    if (e.ctrlKey || e.metaKey || e.shiftKey || e.altKey) return;
    const a = e.target.closest('a');
    if (a) { e.preventDefault(); go(Number(a.hash.slice(4))-1) }
  });
  document.addEventListener('keydown', e => {
    if (e.ctrlKey || e.metaKey || e.altKey || e.isComposing || $('intro').open) return;
    if (e.key === 'Escape') {
      e.preventDefault();
      if (input.value) { input.value = ''; rebuild(true) }
      else { input.blur(); openShelf(false) }
      return;
    }
    if (e.target === input) return;
    if (e.key === '/') { e.preventDefault(); openShelf(true); input.focus(); input.select(); return }
    if (root.classList.contains('open')) return;
    if (e.key === 'ArrowLeft') go(current-1);
    if (e.key === 'ArrowRight') go(current+1);
  });
  narrow.addEventListener('change', () => openShelf(false));
  window.addEventListener('hashchange', () => {
    const i = fromHash();
    if (valid(i)) show(i);
    else if (!location.hash) show(0);
  });
  const saved = Number(get('current'));
  const first = valid(fromHash()) ? fromHash() : valid(saved) ? saved : 0;
  root.classList.add('ready');
  if (location.hash !== '#ch-' + (first+1)) {
    try { history.replaceState(null, '', '#ch-' + (first+1)) } catch {}
  }
  show(first);
})();
