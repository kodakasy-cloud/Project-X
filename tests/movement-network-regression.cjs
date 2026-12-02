const fs = require('node:fs');
const vm = require('node:vm');
const assert = require('node:assert/strict');
const handlers = new Map(), intervals = [], nodes = new Map();
const drawing = new Proxy({}, {get:(o,k)=>o[k]??(()=>{}),set:(o,k,v)=>(o[k]=v,true)});
function el(id) {
  if (!nodes.has(id)) nodes.set(id,{hidden:id==='game',dataset:{},getContext:()=>drawing,getBoundingClientRect:()=>({width:640,height:360}),addEventListener(){},focus(){},width:640,height:360});
  return nodes.get(id);
}
const window = {addEventListener(n,f){if(!handlers.has(n))handlers.set(n,[]);handlers.get(n).push(f);},dispatchEvent(e){for(const f of handlers.get(e.type)||[])f(e);}};
let ws;
let now=1000;
class Socket { static OPEN=1; constructor(){ws=this;this.readyState=1;this.bufferedAmount=0;this.sent=[];} send(s){this.sent.push(JSON.parse(s));} close(){this.readyState=3;} }
const sandbox={window,document:{getElementById:el,createElement:()=>el('terrain'),querySelectorAll:()=>[],addEventListener(){},hidden:false},devicePixelRatio:1,ResizeObserver:class{observe(){}},MutationObserver:class{observe(){}},setInterval:(f,ms)=>{intervals.push({f,ms});return intervals.length;},clearInterval(){},setTimeout(){},clearTimeout(){},requestAnimationFrame:()=>1,cancelAnimationFrame(){},performance:{now:()=>now},CustomEvent:class{constructor(type,opts){this.type=type;this.detail=opts.detail;}},Event:class{constructor(type){this.type=type;}},WebSocket:Socket,location:{protocol:'http:',host:'127.0.0.1:3100'},AbortSignal,TextEncoder,console,fetch:async path=>({ok:true,json:async()=>path.endsWith('/me')?{username:'test',role:'admin'}:{api_version:1,second_of_day:0,day:1,version:'0.1.0'}})};
vm.createContext(sandbox);
(async()=>{
 const source=fs.readFileSync('crates/game-core/src/world/map.rs','utf8');
 const constant=name=>Number(source.match(new RegExp(`pub const ${name}: f32 = ([0-9.]+);`))[1]);
 const solids=Array.from(source.split('pub const SOLIDS:')[1].split('= [')[1].matchAll(/\(([0-9., ]+)\)/g),m=>m[1].split(',').map(Number));
 assert.equal(solids.length,22);
 const map={width:constant('WIDTH'),height:constant('HEIGHT'),radius:constant('RADIUS'),solids};
 assert.equal(map.width,1280);assert.equal(map.height,896);
 const assets=fs.readFileSync('server/src/http/assets.rs','utf8');
 const paths=Array.from(assets.matchAll(/include_str!\("\.\.\/\.\.\/\.\.\/(client\/src\/[^"]+)"\)/g),m=>m[1]);
 assert.equal(paths.length,9);
 const bundle=files=>files.map(f=>fs.readFileSync(f,'utf8')).join('\n');
 vm.runInContext(bundle(paths.slice(0,6)),sandbox,{filename:'app.js'});
 vm.runInContext(`const PX_MAP = ${JSON.stringify(map)};\n`+bundle(paths.slice(6)),sandbox,{filename:'graphics.js'});
 assert.equal(vm.runInContext('walkable(1050, 300)',sandbox),false);
 assert.equal(vm.runInContext('walkable(1050, 450)',sandbox),true);
 assert.equal(vm.runInContext('walkable(9, 450)',sandbox),false);
 assert.equal(vm.runInContext('walkable(560, 450)',sandbox),true);
 await new Promise(resolve=>setImmediate(resolve));
 assert.equal(el('game').hidden,false);assert.match(el('player-name').textContent,/ADM/);
 const receive=d=>ws.onmessage({data:JSON.stringify(d)});
 receive({type:'welcome',protocol:3});const ping=ws.sent.at(-1);assert.equal(ping.type,'ping');receive({type:'pong',nonce:ping.nonce});
 const frame=(x,tick)=>receive({type:'world_frame',tick,x,y:450,facing:'east',entities:[{id:1,x:540,y:400,kind:'npc'}]});
 frame(560,1);
 const input=intervals.find(i=>i.ms===20).f;
 window.dispatchEvent({type:'keydown',key:'d',code:'KeyD',target:{closest:()=>null},preventDefault(){}});input();assert.deepEqual(ws.sent.at(-1),{type:'move',dx:1,dy:0});
 frame(568,2);assert.match(el('movement-debug').textContent,/X 568\.0/);
 now+=80;window.dispatchEvent({type:'keyup',key:'d',code:'KeyD'});input();assert.deepEqual(ws.sent.at(-1),{type:'move',dx:0,dy:0});
 const count=ws.sent.length;input();assert.equal(ws.sent.length,count);
 console.log('PASS: authenticated account, welcome/pong, snapshot, keyboard -> WebSocket, authoritative position, stop, idle suppression');
})().catch(e=>{console.error(e);process.exitCode=1;});
