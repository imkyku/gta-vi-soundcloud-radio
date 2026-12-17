'use strict';
const secretToken = /^s-[a-z0-9_-]+$/i;

function embedSource(code) {
  // Extract the URL as text. Pasted HTML is never inserted into the page.
  const tag = code.match(/^<iframe\b((?:[^"'<>]|"[^"]*"|'[^']*')*)>/i);
  if (!tag) return null;
  const attributes = tag[1].matchAll(/\s+([^=\s]+)(?:\s*=\s*(?:"([^"]*)"|'([^']*)'|[^\s]+))?/g);
  const sources = [...attributes].filter(([, name]) => name.toLowerCase() === 'src');
  if (sources.length !== 1) return null;
  const [, , doubleQuoted, singleQuoted] = sources[0];
  return (doubleQuoted ?? singleQuoted ?? '').replace(/&amp;/gi, '&');
}

function httpsUrl(value) {
  const url = new URL(value);
  return url.protocol === 'https:' && !url.port && !url.username && !url.password ? url : null;
}

function soundSource(value) {
  const input = value.trim();
  if (!input || input.length > 8192) return null;
  try {
    const raw = input.startsWith('<') ? embedSource(input) : input;
    if (!raw) return null;
    let u = httpsUrl(raw);
    if (!u) return null;
    if (u.hostname === 'w.soundcloud.com') {
      if (!/^\/player\/?$/.test(u.pathname) || u.searchParams.getAll('url').length !== 1) return null;
      u = httpsUrl(u.searchParams.get('url'));
      if (!u) return null;
    }

    const tokens = u.searchParams.getAll('secret_token');
    if (tokens.length > 1 || (tokens.length === 1 && !secretToken.test(tokens[0]))) return null;
    const token = tokens[0];
    const path = u.pathname.replace(/\/$/,'');
    if (u.hostname === 'api.soundcloud.com') {
      const apiPath = path.replace(/%3a/gi, ':');
      const item = apiPath.match(/^\/(tracks|playlists)\/(?:soundcloud:(\1):)?[0-9]+$/);
      if (!item) return null;
      return {
        url: u.origin + apiPath + (token ? '?secret_token=' + token : ''),
        playlist: item[1] === 'playlists',
        private: Boolean(token)
      };
    }
    if (!['soundcloud.com','www.soundcloud.com','m.soundcloud.com'].includes(u.hostname)) return null;
    if (/^\/(discover|you|search|stream|settings|upload|pages|stations)\//i.test(path)) return null;
    const item = path.match(/^\/[a-z0-9_-]+\/(sets\/)?[a-z0-9_-]+(?:\/(s-[a-z0-9_-]+))?$/i);
    if (!item || (item[2] && token)) return null;
    return {
      url: 'https://soundcloud.com' + path + (token ? '?secret_token=' + token : ''),
      playlist: Boolean(item[1]),
      private: Boolean(token || item[2])
    };
  } catch { return null; }
}

const $ = id => document.getElementById(id);
const bridge = window.chrome?.webview;
const send = (kind, data={}) => bridge?.postMessage({kind,...data});
const statusLine = (text,error=false) => {
  $('status').className = error ? 'error' : '';
  $('status').textContent = text;
};
let mode = 'off', radio = false, art = false, ready = false, widget, active, playing = false;
let generation=0, coverVersion=0, current='', timer, armTimer, playTimer, scriptTask, context, oscillator;
const storageKey = 'cloud-radio.public.v1'; // Keep links saved by v0.1.
function showSource(source) {
  $('source').value = source.private ? '' : source.url;
  $('source').placeholder = source.private ? 'Приватная ссылка скрыта · можно заменить' : 'Ссылка или код SoundCloud';
}
function fail(message) {
  statusLine(message,true);
  send('error',{message});
}
function prime() {
  // Open the WebView2 renderer session before permitting playback. This
  // near-silent signal is below -170 dBFS and is never written to disk.
  try {
    if (!context) {
      context = new AudioContext();
      oscillator = context.createOscillator();
      const gain = context.createGain();
      gain.gain.value = 1e-9;
      oscillator.connect(gain).connect(context.destination);
      oscillator.start();
    }
    context.resume().catch(()=>{});
  } catch { fail('Не удалось подготовить звук WebView2.'); }
}
function report(v) {
  playing = v;
  send('state',{playing:v});
  if (v) clearTimeout(playTimer);
}
function enforce() {
  if (!ready || !radio) return;
  clearTimeout(playTimer);
  if (mode === 'live') {
    widget.play();
    statusLine('Станция выбрана. Запускаю трек…');
    playTimer = setTimeout(()=>{
      if (!playing && mode==='live') fail('Нет звука. Нажмите ▶ в плеере или смените трек.');
    },10000);
  } else {
    widget.pause();
    report(false);
    statusLine(mode==='off' ? 'Пауза. Выберите SoundCloud на колесе радио.' : 'Подключаю звук к игре…');
  }
}
function command(msg) {
  if (msg==='radio' || msg==='preview') {
    radio=msg==='radio';
    $('mode').textContent=radio?'В игре':'Проверка';
    $('help').textContent=radio?'Воспроизведением управляет радио в игре.':'Нажмите ▶ для проверки. Перед запуском игры закройте это окно.';
    let saved;
    try { saved=soundSource(localStorage.getItem(storageKey)||''); } catch {}
    if (saved) {
      showSource(saved);
      openTrack(saved);
    } else send('empty');
  } else if (msg==='art') {
    art=true;
    if (ready) {current=''; metadata();}
  } else if (radio && ['arm','live','off'].includes(msg)) {
    mode=msg;
    clearTimeout(armTimer);
    if (mode==='arm') {
      prime();
      armTimer=setTimeout(()=>{if(mode==='arm')fail('Нет связи со звуком игры. Проверьте микшер и журнал.');},12000);
    }
    if (mode==='off' && context) context.suspend().catch(()=>{});
    enforce();
  } else if (radio && ready && mode==='live' && (msg==='next'||msg==='prev')) {
    if (active.playlist) widget[msg]();
    else { widget.seekTo(0); widget.play(); }
  }
}

function artwork(url,id,token) {
  try {
    const src = new URL(url);
    if (src.protocol!=='https:' || !/^i\d+\.sndcdn\.com$/.test(src.hostname) || src.port || src.username || src.password) return;
    const img = new Image();
    img.crossOrigin='anonymous';
    img.onload=()=>{
      if (token!==coverVersion) return;
      try {
        const c=document.createElement('canvas');
        const side = 256;
        c.width = c.height = side;
        const ctx = c.getContext('2d');
        const size=Math.min(img.naturalWidth,img.naturalHeight);
        ctx.drawImage(img, (img.naturalWidth-size)/2, (img.naturalHeight-size)/2, size, size, 0, 0, side, side);
        const { data } = ctx.getImageData(0, 0, side, side);
        const byteHex = Array.from({ length: 256 }, (_, value) => value.toString(16).padStart(2, '0'));
        const hex = Array.from(data, byte => byteHex[byte]).join('');
        send('cover_rgba', { id, hex });
      } catch { /* No CORS access: leave station icon. */ }
    };
    img.src=src.href;
  } catch {}
}
function metadata() {
  const gen=generation;
  widget.getCurrentSound(s=>{
    if (gen!==generation || !s || !s.title) return;
    const id=String(s.id || s.urn || s.title).slice(0,160);
    if (current===id) return;
    current=id;
    const token=++coverVersion;
    send('track',{id,title:String(s.title).slice(0,220),artist:String(s.publisher_metadata?.artist || s.user?.username || 'SoundCloud').slice(0,220)});
    if (art && s.artwork_url) artwork(s.artwork_url,id,token);
  });
}
function api() {
  if (window.SC?.Widget) return Promise.resolve();
  if (!scriptTask) scriptTask = new Promise((resolve,reject)=>{
    const script=document.createElement('script');
    script.src='https://w.soundcloud.com/player/api.js';
    script.onload=()=>window.SC?.Widget?resolve():reject();
    script.onerror=()=>{script.remove();reject();};
    document.head.append(script);
  }).catch(()=>{scriptTask=null;throw Error('widget');});
  return scriptTask;
}

async function openTrack(source) {
  const {url} = source;
  const gen=++generation;
  clearTimeout(timer);
  clearTimeout(playTimer);
  if (ready) widget.pause();
  ready=false; current=''; active=source; ++coverVersion;
  report(false);
  send('track',{id:'',title:'SoundCloud',artist:''});
  $('widget').replaceChildren();
  statusLine('Загружаю плеер SoundCloud…');
  timer=setTimeout(()=>{ if (!ready && gen===generation) fail('Нет ответа SoundCloud. Проверьте интернет и ссылку.'); },18000);
  try {
    await api();
    if (gen!==generation) return;
    const frame=document.createElement('iframe');
    frame.title='SoundCloud';
    frame.allow='autoplay; encrypted-media';
    frame.src='https://w.soundcloud.com/player/?'+new URLSearchParams({
      url,auto_play:'false',color:'#ff6500',show_artwork:'true',show_user:'true',visual:'false',single_active:'false'
    });
    $('widget').replaceChildren(frame);
    const W=window.SC.Widget;
    widget=W(frame);
    const bind=(event,listener)=>widget.bind(event,(...a)=>{if(gen===generation)listener(...a);});
    bind(W.Events.READY,()=>{
      clearTimeout(timer);
      ready=true;
      try {
        localStorage.setItem(storageKey,url);
        send('saved');
        $('hide').hidden=!radio;
      } catch { fail('Не удалось сохранить ссылку.'); }
      send('ready');
      statusLine('Плеер готов. Нажмите ▶ для проверки.');
      metadata();
      enforce();
    });
    bind(W.Events.PLAY,()=>{
      if (radio && mode!=='live') {widget.pause();report(false);return;}
      report(true); metadata(); statusLine(radio?'Музыка играет через радио.':'Проверка воспроизведения.');
    });
    bind(W.Events.PAUSE,()=>report(false));
    bind(W.Events.FINISH,()=>{
      report(false);
      if (radio && mode==='live') widget.getCurrentSoundIndex(i=>{
        if (gen!==generation || mode!=='live') return;
        widget.getSounds(list=>{
          if (gen!==generation || mode!=='live' || !list || i!==list.length-1) return;
          if (list.length>1) widget.skip(0); else widget.seekTo(0);
          widget.play();
        });
      });
    });
    if (W.Events.ERROR) bind(W.Events.ERROR,()=>{
      clearTimeout(timer); report(false);
      fail('Трек недоступен. Проверьте разрешение на встраивание.');
    });
  } catch { if(gen===generation){clearTimeout(timer);fail('Не удалось загрузить виджет SoundCloud. Повторите попытку.');} }
}
$('choose').addEventListener('submit',e=>{
  e.preventDefault();
  const source=soundSource($('source').value);
  if (!source) {
    statusLine('Вставьте полную ссылку SoundCloud или код из «Поделиться → Встроить».',true);
    return;
  }
  showSource(source);
  openTrack(source);
});
$('hide').onclick=()=>send('hide');
if (bridge) {
  bridge.addEventListener('message', e=>command(e.data));
  send('boot');
} else command('preview');
