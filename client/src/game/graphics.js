(() => {
  'use strict';
  const canvas = document.getElementById('world-view');
  const fps = document.getElementById('fps');
  const game = document.getElementById('game');
  const ctx = canvas.getContext('2d', {alpha:false});
  if (!ctx) { document.getElementById('fps').textContent = 'Canvas indisponível'; return; }
  const W = PX_MAP.width, H = PX_MAP.height;
  const camera = {x:640,y:448,zoom:1};
  const held = new Set();
  let lastSent = {dx:0,dy:0}, lastSentAt = -Infinity;
  let velocity = {x:0,y:0}, snapshotAt = 0;
  const keyMap = {w:'up',a:'left',s:'down',d:'right',ArrowUp:'up',ArrowLeft:'left',ArrowDown:'down',ArrowRight:'right'};
  let authoritative = null, visual = null;
  const peers = new Map();
  let target = null, previous = 0, frames = 0, elapsed = 0, raf = 0;
  window.addEventListener('px-world-frame', event=>{const next=event.detail;
    const ticks=authoritative ? next.tick-authoritative.tick : 0;
    if(ticks>0 && ticks<=4){
      const vx=(next.x-authoritative.x)*20/ticks, vy=(next.y-authoritative.y)*20/ticks;
      velocity=Math.hypot(vx,vy)<=161?{x:vx,y:vy}:{x:0,y:0};
    }else velocity={x:0,y:0};
    authoritative=next; snapshotAt=performance.now();const seen=new Set(); for(const e of event.detail.entities){seen.add(e.id);const old=peers.get(e.id);if(old){old.tx=e.x;old.ty=e.y;old.facing=e.facing;old.name=e.name;}else peers.set(e.id,{...e,tx:e.x,ty:e.y});}for(const id of peers.keys())if(!seen.has(id))peers.delete(id);if(!visual){visual={x:authoritative.x,y:authoritative.y};camera.x=visual.x;camera.y=visual.y;}});
  window.addEventListener('px-world-reset',()=>{authoritative=null;visual=null;peers.clear();held.clear();target=null;lastSent={dx:0,dy:0};lastSentAt=-Infinity;velocity={x:0,y:0};});
  function sendInput(dx,dy){window.dispatchEvent(new CustomEvent('px-move',{detail:{dx,dy}}));}
  // One rate-limited scheduler: changes are sent immediately when budget allows.
  function inputUpdate(){
    if(!authoritative)return;
    let dx=0,dy=0;
    if(!game.hidden&&!document.hidden){
      dx=Number(held.has('right'))-Number(held.has('left'));
      dy=Number(held.has('down'))-Number(held.has('up'));
      if(target && performance.now()>target.until)target=null;
      if(target&&!dx&&!dy){dx=target.x-authoritative.x;dy=target.y-authoritative.y;const distance=Math.hypot(dx,dy);if(distance<12){target=null;dx=dy=0;}else{dx/=distance;dy/=distance;}}
    }
    const now=performance.now(), changed=dx!==lastSent.dx||dy!==lastSent.dy;
    if(now-lastSentAt<80)return;
    if(!changed && (!(dx||dy)||now-lastSentAt<100))return;
    sendInput(dx,dy);lastSent={dx,dy};lastSentAt=now;
  }
  setInterval(inputUpdate,20);
  const clamp = (n,min,max) => Math.min(max,Math.max(min,n));
  const terrain = buildTerrain(W, H);
  function resize(){const box=canvas.getBoundingClientRect();const dpr=Math.min(devicePixelRatio||1,2);canvas.width=Math.max(1,Math.round(box.width*dpr));canvas.height=Math.max(1,Math.round(box.height*dpr));}
  new ResizeObserver(resize).observe(canvas);resize();
  function scale(){return Math.min(canvas.width/640,canvas.height/360)*camera.zoom;}
  function zoom(value){camera.zoom=clamp(value,.75,2.5);document.getElementById('zoom-value').textContent=`${Math.round(camera.zoom*100)}%`;}
  document.getElementById('zoom-in').onclick=()=>zoom(camera.zoom+.25);
  document.getElementById('zoom-out').onclick=()=>zoom(camera.zoom-.25);
  document.getElementById('recenter').onclick=()=>{if(visual){camera.x=visual.x;camera.y=visual.y;}target=null;zoom(1);};
  window.addEventListener('keydown',e=>{if(game.hidden||document.hidden||e.ctrlKey||e.altKey||e.metaKey||e.target.closest?.("input,textarea,select,[contenteditable]"))return;const dir=keyMap[e.code?.startsWith('Key')?e.code.slice(3).toLowerCase():e.key.length===1?e.key.toLowerCase():e.key];if(dir){e.preventDefault();held.add(dir);target=null;inputUpdate();}});
  window.addEventListener('keyup',e=>{held.delete(keyMap[e.code?.startsWith('Key')?e.code.slice(3).toLowerCase():e.key.length===1?e.key.toLowerCase():e.key]);inputUpdate();});
  document.addEventListener('focusin',e=>{if(e.target.closest?.('input,textarea,select,[contenteditable]'))stopInput();});
  function stopInput(){held.clear();target=null;inputUpdate();} canvas.addEventListener('blur',stopInput);window.addEventListener('blur',stopInput);
  canvas.addEventListener('pointerdown',e=>{canvas.focus({preventScroll:true});const b=canvas.getBoundingClientRect();const s=scale();target={until:performance.now()+6000,x:clamp(camera.x+((e.clientX-b.left)*canvas.width/b.width-canvas.width/2)/s,0,W),y:clamp(camera.y+((e.clientY-b.top)*canvas.height/b.height-canvas.height/2)/s,0,H)};inputUpdate();});
  canvas.addEventListener('wheel',e=>{e.preventDefault();zoom(camera.zoom+(e.deltaY<0?.25:-.25));},{passive:false});
  document.querySelectorAll('[data-direction]').forEach(button=>{const dir=button.dataset.direction;button.addEventListener('pointerdown',e=>{e.preventDefault();button.setPointerCapture(e.pointerId);held.add(dir);target=null;inputUpdate();});for(const event of ['pointerup','pointercancel','lostpointercapture'])button.addEventListener(event,()=>{held.delete(dir);inputUpdate();});});
  function frame(now){const realDt=previous?(now-previous)/1000:0;const dt=Math.min(realDt,.05);previous=now;if(authoritative&&visual){const horizon=Math.min(.08,Math.max(0,(now-snapshotAt)/1000));
    let gx=authoritative.x,gy=authoritative.y;
    if((lastSent.dx||lastSent.dy)&&velocity.x*lastSent.dx+velocity.y*lastSent.dy>0){
      if(walkable(gx+velocity.x*horizon,gy))gx+=velocity.x*horizon;
      if(walkable(gx,gy+velocity.y*horizon))gy+=velocity.y*horizon;
    }
    const alpha=1-Math.exp(-24*dt);visual.x+=(gx-visual.x)*alpha;visual.y+=(gy-visual.y)*alpha;const follow=1-Math.exp(-18*dt);camera.x+=(visual.x-camera.x)*follow;camera.y+=(visual.y-camera.y)*follow;}const s=scale();ctx.imageSmoothingEnabled=false;ctx.fillStyle='#172a22';ctx.fillRect(0,0,canvas.width,canvas.height);ctx.drawImage(terrain,canvas.width/2-camera.x*s,canvas.height/2-camera.y*s,W*s,H*s);function drawEntity(x,y,kind,facing,name,own){const px=canvas.width/2+(x-camera.x)*s,py=canvas.height/2+(y-camera.y)*s;ctx.save();ctx.translate(px,py);ctx.scale(s,s);ctx.fillStyle='#18251f99';ctx.fillRect(-12,-3,24,7);ctx.fillStyle=kind==='player'?(own?'#6d9dcc':'#77ba94'):kind==='npc'?'#c9a45d':kind==='creature'?'#9d7854':'#807f75';ctx.fillRect(-9,-23,18,21);ctx.fillStyle=kind==='object'?'#b0a99b':'#d4b38e';ctx.fillRect(-7,-31,14,12);if(kind==='player'){ctx.fillStyle='#243749';const eye=facing==='west'?-5:facing==='east'?4:0;ctx.fillRect(eye,-26,3,3);}if(kind==='player'){ctx.font='12px sans-serif';ctx.textAlign='center';ctx.strokeStyle='#18251f';ctx.lineWidth=3;ctx.strokeText(name||'Você',0,-39);ctx.fillStyle='#f4f0dc';ctx.fillText(name||'Você',0,-39);}ctx.restore();}const visible=[];for(const peer of peers.values()){const blend=1-Math.exp(-16*dt);peer.x+=(peer.tx-peer.x)*blend;peer.y+=(peer.ty-peer.y)*blend;visible.push(peer);}if(visual)visible.push({x:visual.x,y:visual.y,kind:'player',facing:authoritative.facing,own:true});visible.sort((a,b)=>a.y-b.y).forEach(e=>drawEntity(e.x,e.y,e.kind,e.facing,e.name,e.own));if(realDt>0){frames++;elapsed+=realDt;}if(elapsed>=1){const rate=Math.round(frames/elapsed);fps.textContent=`${rate} FPS`;fps.dataset.quality=rate>=55?'good':rate>=30?'fair':'poor';frames=0;elapsed=0;}raf=requestAnimationFrame(frame);}
  function syncRendering(){
    cancelAnimationFrame(raf); stopInput(); previous=0; frames=0; elapsed=0;
    fps.textContent='— FPS'; fps.dataset.quality='offline';
    if(!document.hidden && !game.hidden){resize();raf=requestAnimationFrame(frame);}
  }
  document.addEventListener('visibilitychange',syncRendering);
  new MutationObserver(syncRendering).observe(game,{attributes:true,attributeFilter:['hidden']});
  syncRendering();
})();
