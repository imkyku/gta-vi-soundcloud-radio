// Offline control tests. No network, WebView2, audio, or game needed.
const {test}=require('node:test');
const assert=require('node:assert/strict');
const fs=require('node:fs'),vm=require('node:vm'),path=require('node:path');
const src=fs.readFileSync(path.resolve(__dirname,'../player/www/radio.js'),'utf8');
const playlist='https://soundcloud.com/artist/sets/mix';
const track='https://soundcloud.com/artist/song';
const privatePlaylist='https://api.soundcloud.com/playlists/soundcloud:playlists:123456789?secret_token=s-example123';
const widgetUrl='https://w.soundcloud.com/player/?url='+encodeURIComponent(privatePlaylist)+'&auto_play=true';
function player(saved='',api=true,cover=false) {
  const elements={}, events=[],calls=[],widgets=[];
  const coverPixels = new Uint8ClampedArray(256 * 256 * 4);
  coverPixels.set([0x12, 0xAB, 0x00, 0xFF]);
  let listener;
  const widgetFactory=frame=>{
    const hooks={};
    const widget={
      bind:(name,fn)=>hooks[name]=fn,
      emit:name=>hooks[name](), frame,
      play:()=>calls.push('play'),pause:()=>calls.push('pause'),
      getCurrentSound:cb=>cb({
        title:'Чай',user:{username:'cloud'},id:87,
        artwork_url: cover ? 'https://i1.sndcdn.com/test.jpg' : undefined
      }),
      getCurrentSoundIndex:cb=>cb(1),getSounds:cb=>cb([1,2]),
      skip:i=>calls.push('skip'+i),seekTo:i=>calls.push('seek'+i),
      next:()=>calls.push('next'),prev:()=>calls.push('prev')
    };
    widgets.push(widget);
    return widget;
  };
  widgetFactory.Events={PLAY:'play',PAUSE:'pause',READY:'ready',FINISH:'finish',ERROR:'error'};
  const sandbox={
    window:{chrome:{webview:{postMessage:m=>events.push(m),addEventListener:(_,fn)=>listener=fn}},
            SC:api?{Widget:widgetFactory}:undefined},
    document:{
      getElementById:id=>elements[id]??={addEventListener(key,fn){this[key]=fn},replaceChildren(){}},
      createElement:tag=>({
        remove(){},
        ...(tag === 'canvas' && {
          getContext:()=>({drawImage(){},getImageData:()=>({data:coverPixels})})
        })
      }),head:{append(s){s.onerror()}}
    },localStorage:{getItem:()=>saved,setItem:(_,url)=>saved=url},
    URL,URLSearchParams,setTimeout:()=>0,clearTimeout(){},
    Image:class {
      naturalWidth=400; naturalHeight=300;
      set src(_) { this.onload(); }
    },
    AudioContext:class { createGain(){return {gain:{},connect(){}}} createOscillator(){return {connect:g=>g,start(){}}}
      resume(){return Promise.resolve()} suspend(){return Promise.resolve()} }
  };
  vm.createContext(sandbox); vm.runInContext(src,sandbox);
  return {events,calls,widgets,elements,cmd:data=>listener({data}),source:sandbox.soundSource,
    getSaved:()=>saved, submit:value=>{sandbox.document.getElementById('source').value=value;elements.choose.submit({preventDefault(){}})}};
}
const tick=()=>new Promise(resolve=>setImmediate(resolve));
test('public links are normalized and invalid sources are rejected',()=>{
  let p=player();
  for(let u of [playlist,track])assert.equal(p.source(u+'/?utm_medium=share#x').url,u);
  assert.equal(p.source('https://m.soundcloud.com/artist/song').url,track);
  for(let u of ['javascript:foo','https://soundcloud.com.bad.org/a/b','file:///c:/x','https://user@soundcloud.com/a/b',
   'https://soundcloud.com/you/likes',track+'?secret_token=hi','http://soundcloud.com/u/s'])
    assert.equal(p.source(u),null,u);
});
test('private embed preserves its access token and keeps playlist controls',async()=>{
  const p=player();
  p.cmd('radio');
  p.submit(`<iframe width="100%" src="${widgetUrl.replaceAll('&','&amp;')}" allow="autoplay; encrypted-media"></iframe><div>Caption</div>`);
  await tick();
  const w=p.widgets[0];
  const frameUrl=new URL(w.frame.src);
  assert.equal(frameUrl.searchParams.get('url'),privatePlaylist);
  assert.equal(frameUrl.searchParams.get('auto_play'),'false');
  w.emit('ready');
  assert.equal(p.getSaved(),privatePlaylist);
  assert.equal(p.elements.source.value,'');
  assert.ok(!JSON.stringify(p.events).includes('s-example123'));
  p.cmd('live'); p.cmd('next'); p.cmd('prev');
  assert.deepEqual(p.calls,['pause','play','next','prev']);
});
test('saved private playlist and secret share URL can be reopened',async()=>{
  const p=player(privatePlaylist);
  const secretLink=playlist+'/s-example123?utm_medium=share';
  assert.equal(p.source(secretLink).url,playlist+'/s-example123');
  assert.equal(p.source(secretLink).playlist,true);
  assert.equal(p.source(secretLink).private,true);
  assert.equal(p.source(widgetUrl).url,privatePlaylist);
  p.cmd('preview'); await tick();
  assert.equal(new URL(p.widgets[0].frame.src).searchParams.get('url'),privatePlaylist);
  assert.equal(p.elements.source.value,'');
});
test('only allowlisted SoundCloud URLs can start a widget',()=>{
  const p=player();
  for(const input of [
    '<iframe src="https://example.org/player/"></iframe>',
    '<iframe src="https://w.soundcloud.com.evil.example/player/?url='+encodeURIComponent(track)+'"></iframe>',
    `<iframe src="${widgetUrl}" src="${widgetUrl}"></iframe>`,
    '<iframe src="javascript:alert(1)"></iframe>',
    'https://w.soundcloud.com/player/?url='+encodeURIComponent('https://example.org/tracks/1'),
    'https://w.soundcloud.com/player/?url='+encodeURIComponent(widgetUrl),
    'https://api.soundcloud.com/playlists/soundcloud:tracks:99',
    privatePlaylist+'&secret_token=s-duplicate',
    privatePlaylist.replace('/playlists/','/users/')
  ]) assert.equal(p.source(input),null,input);
});
test('new install waits for link, only saves on ready',async()=>{
  let p=player();p.cmd('radio');assert.equal(p.events.at(-1).kind,'empty');
  p.submit(playlist);await tick();assert.equal(p.getSaved(),'');
  p.widgets[0].emit('ready');assert.equal(p.getSaved(),playlist);
  assert.equal(p.events.find(e=>e.kind==='track' && e.id==='87').title,'Чай');
  assert.equal(p.calls.at(-1),'pause');
});
test('radio play, switching stations, two skip buttons and no stray play',async()=>{
  let p=player(playlist);p.cmd('radio');p.cmd('arm');await tick();
  const w=p.widgets[0];w.emit('ready');assert.equal(p.calls.at(-1),'pause');
  p.cmd('live');w.emit('play');p.cmd('next');p.cmd('prev');p.cmd('off');p.cmd('next');
  assert.deepEqual(p.calls,['pause','play','next','prev','pause']);
  w.emit('play');assert.equal(p.calls.at(-1),'pause');assert.equal(p.events.at(-1).playing,false);
});
test('late ready follows last command, old widget events ignored',async()=>{
  const p=player(track);p.cmd('radio');p.cmd('live');p.cmd('off');await tick();
  p.widgets[0].emit('ready');assert.ok(!p.calls.includes('play'));
  p.submit(playlist);await tick();p.widgets[1].emit('ready');const count=p.events.length;
  p.widgets[0].emit('error');assert.equal(count,p.events.length);
});
test('preview is manually controlled',async()=>{
  const p=player(track);p.cmd('preview');await tick();p.widgets[0].emit('ready');p.cmd('live');
  assert.deepEqual(p.calls,[]);
});
test('repeat and skip a single track',async()=>{
  const p=player(track);p.cmd('radio');p.cmd('live');await tick();let w=p.widgets[0];w.emit('ready');
  w.getSounds=cb=>cb([1]);w.getCurrentSoundIndex=cb=>cb(0);w.emit('finish');p.cmd('prev');
  assert.deepEqual(p.calls,['play','seek0','play','seek0','play']);
});
test('playlist wraps after last track',async()=>{
  const p=player(playlist);p.cmd('radio');p.cmd('live');await tick();
  let w=p.widgets[0];w.emit('ready');w.emit('finish');assert.deepEqual(p.calls,['play','skip0','play']);
});
test('network failure shows error, no play command',async()=>{
  const p=player(playlist,false);p.cmd('radio');p.cmd('live');await tick();
  assert.equal(p.events.at(-1).kind,'error');assert.deepEqual(p.calls,[]);
});
test('cover goes to the mod as a full RGBA image',async()=>{
  const p=player(track,true,true);
  p.cmd('radio'); p.cmd('art');
  await tick();
  p.widgets[0].emit('ready');
  const image = p.events.find(e=>e.kind==='cover_rgba');
  assert.equal(image.id,'87');
  assert.equal(image.hex.length,256*256*4*2);
  assert.equal(image.hex.slice(0,16),'12ab00ff00000000');
});
