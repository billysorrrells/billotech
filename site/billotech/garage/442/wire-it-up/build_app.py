import json, sys
sys.path.insert(0,'/home/claude/b442')
from steps import STEPS, B, REAL, PARTS, CAP, SM
def R(k):
    full='../img/'+k+'.jpg'; disp=('../img/'+k+'-sm.jpg') if k.startswith(SM) else full
    return dict(s=disp,z=full,c=CAP[k])
data=[dict(b=b,t=t,h=h,img=i,tools=tl,chk=c,real=[R(k) for k in REAL[j]],parts=PARTS[j]) for j,(b,t,h,n,i,tl,c) in enumerate(STEPS)]
html=r'''<!doctype html><html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1,viewport-fit=cover">
<title>Wire It Up &amp; Fire It · step by step · 1972 Olds 442 | Billo Garage</title>
<meta name="description" content="Billy Sorrells' 1972 Olds 442: battery, HEI power, plug wires, vacuum hoses and first start, one step at a time with the book page, his own engine bay photo and a voice for every step.">
<link rel="stylesheet" href="../assets/garage.css?v=20261211g" data-garage>
<style>
*{box-sizing:border-box}body{margin:0;background:#040506;color:#EEF4F2;font:15px/1.5 "Inter",system-ui,sans-serif}
a{color:#7DF7D8}
.wrap{max-width:1180px;margin:0 auto;padding:12px 12px 120px}
.top{display:flex;align-items:center;gap:12px;padding:6px 2px 12px}
.top a.back{font:600 12px/1 "JetBrains Mono",monospace;color:#7B8791;text-decoration:none;letter-spacing:.06em}
.ttl{font:900 clamp(20px,5.4vw,30px)/1.05 "Archivo","Inter",sans-serif;font-stretch:118%;letter-spacing:.02em}
.ttl small{display:block;margin-top:6px;font:600 11px/1 "JetBrains Mono",monospace;color:#2DD6AE;letter-spacing:.12em;text-transform:uppercase}
.bar{height:6px;border-radius:4px;background:#13201d;overflow:hidden;margin:4px 0 14px}.bar i{display:block;height:100%;width:0;background:linear-gradient(90deg,#2DD6AE,#4C86FF);transition:width .3s}
.grid{display:grid;grid-template-columns:280px 1fr;gap:14px}
@media(max-width:860px){.grid{grid-template-columns:1fr}.side{order:2}}
.plate{background:linear-gradient(180deg,rgba(255,255,255,.035),rgba(0,0,0,.25)),#111418;border:1px solid #20262C;border-radius:16px;box-shadow:inset 0 1px 0 rgba(255,255,255,.07)}
.side{padding:10px;max-height:calc(100vh - 40px);overflow:auto;position:sticky;top:10px;align-self:start}
@media(max-width:860px){.side{position:static;max-height:none}}
.blk{font:700 10px/1 "Archivo",sans-serif;font-stretch:118%;letter-spacing:.2em;text-transform:uppercase;color:#7B8791;margin:12px 6px 6px}
.blk:first-child{margin-top:4px}
.si{display:flex;gap:8px;align-items:center;width:100%;text-align:left;background:none;border:0;color:#DEEAE6;padding:7px 8px;border-radius:9px;cursor:pointer;font:500 13px/1.25 "Inter",sans-serif}
.si:hover{background:rgba(255,255,255,.04)}.si.on{background:rgba(45,214,174,.12);color:#fff;box-shadow:inset 0 0 0 1px rgba(45,214,174,.35)}
.si b{flex:0 0 26px;height:22px;display:grid;place-items:center;border-radius:6px;background:#0B0D10;font:600 11px/1 "JetBrains Mono",monospace;color:#7B8791}
.si.done b{background:#1c6b58;color:#021410}.si.on b{background:#2DD6AE;color:#021410}
.main{padding:14px}
.kick{display:flex;justify-content:space-between;align-items:center;gap:10px;flex-wrap:wrap;font:600 11px/1 "JetBrains Mono",monospace;color:#2DD6AE;letter-spacing:.1em;text-transform:uppercase}
h1.st{margin:8px 0 12px!important;font:900 clamp(24px,5vw,36px)/1.05 "Archivo",sans-serif!important;font-stretch:115%}
.pics{display:grid;gap:10px;grid-template-columns:repeat(auto-fill,minmax(250px,1fr))}
.pics figure.real{border-color:rgba(139,108,255,.45)}.pics figure.real figcaption{color:#cbbcff;border-color:rgba(139,108,255,.5)}
.pics figure.lead{grid-column:1/-1}.pics figure.lead img{max-height:56vh}
.pics img{aspect-ratio:auto}
.sec{margin:16px 0 8px;font:700 10px/1 "Archivo",sans-serif;font-stretch:118%;letter-spacing:.2em;text-transform:uppercase;color:#7B8791;display:flex;justify-content:space-between;align-items:center;gap:8px}
.sec a{color:#7DF7D8;text-decoration:none;font:600 11px/1 "JetBrains Mono",monospace;letter-spacing:.04em;text-transform:none}
.m3d{position:relative;height:min(52vh,460px);border-radius:12px;overflow:hidden;background:radial-gradient(ellipse at 50% 40%,#0c1a17,#020605 70%);border:1px solid #0E2A25}
.m3d canvas{display:block;width:100%;height:100%}
.m3d .ld{position:absolute;inset:0;display:grid;place-items:center;text-align:center;font:600 13px/1.5 "Inter",sans-serif;color:#DEEAE6}
.m3d .ld button{margin-top:8px}
.m3d .hint{position:absolute;right:10px;bottom:8px;font:500 10.5px/1 "JetBrains Mono",monospace;color:#7B8791;pointer-events:none}
.lit{display:flex;flex-wrap:wrap;gap:6px;margin-top:8px}.lit span{font:600 11.5px/1 "Inter",sans-serif;padding:6px 8px;border-radius:7px;background:rgba(45,214,174,.12);border:1px solid rgba(45,214,174,.4);color:#7DF7D8;cursor:pointer}
.pics figure{margin:0;background:#020605;border:1px solid #0E2A25;border-radius:12px;overflow:hidden;position:relative;cursor:zoom-in}
.pics img{display:block;width:100%;height:auto;max-height:62vh;object-fit:contain;background:#020605}
.pics figcaption{position:absolute;left:8px;bottom:8px;max-width:calc(100% - 16px);font:700 9.5px/1 "Archivo",sans-serif;letter-spacing:.18em;text-transform:uppercase;background:rgba(2,6,5,.85);color:#7DF7D8;padding:5px 7px;border-radius:5px;border:1px solid rgba(45,214,174,.35)}
.voice{display:flex;align-items:center;gap:12px;margin:14px 0;padding:10px 12px;border-radius:12px;background:#020605;border:1px solid #0E2A25}
.play{flex:0 0 54px;height:54px;border-radius:50%;border:2px solid #2DD6AE;background:radial-gradient(circle,#0f3a31,#020605);color:#7DF7D8;font-size:20px;cursor:pointer;box-shadow:0 0 18px rgba(45,214,174,.35)}
.play.on{background:#2DD6AE;color:#021410}
.vbody{flex:1;min-width:0}.vbody .lab{font:700 9.5px/1 "Archivo",sans-serif;letter-spacing:.2em;text-transform:uppercase;color:#7B8791}
.scrub{height:6px;margin-top:9px;border-radius:4px;background:#13201d;cursor:pointer;position:relative}.scrub i{position:absolute;left:0;top:0;bottom:0;width:0;background:#2DD6AE;border-radius:4px}
.tm{font:500 11px/1 "JetBrains Mono",monospace;color:#7B8791;margin-top:7px}
.auto{font:600 11px/1.3 "Inter",sans-serif;color:#DEEAE6;display:flex;align-items:center;gap:6px;white-space:nowrap}
.txt{font-size:17px;line-height:1.55;color:#EEF4F2}.txt b{color:#7DF7D8}
.chips{display:flex;flex-wrap:wrap;gap:8px;margin-top:14px}
.chip{display:flex;gap:8px;align-items:flex-start;padding:9px 11px;border-radius:10px;font:500 13px/1.35 "Inter",sans-serif;border:1px solid}
.chip.tool{border-color:rgba(76,134,255,.45);background:rgba(76,134,255,.08)}.chip.chk{border-color:rgba(45,214,174,.45);background:rgba(45,214,174,.08)}
.chip i{font-style:normal;font:700 9.5px/1.6 "Archivo",sans-serif;letter-spacing:.16em;text-transform:uppercase;color:#7B8791;white-space:nowrap}
.nav{position:fixed;left:0;right:0;bottom:0;z-index:20;padding:10px 12px calc(10px + env(safe-area-inset-bottom));background:rgba(9,11,13,.94);backdrop-filter:saturate(160%) blur(22px);border-top:1px solid #20262C}
.nav .in{max-width:1180px;margin:0 auto;display:flex;gap:10px;align-items:center}
.btn{border:1px solid #2A3138;background:#111418;color:#EEF4F2;padding:13px 16px;border-radius:12px;font:700 14px/1 "Inter",sans-serif;cursor:pointer}
.btn.go{flex:1;background:#2DD6AE;color:#021410;border-color:#2DD6AE}.btn.dn.on{background:#1c6b58;border-color:#2DD6AE}
.btn:disabled{opacity:.35}
.zoom{position:fixed;inset:0;z-index:50;background:rgba(0,0,0,.94);display:none;overflow:auto;cursor:zoom-out}.zoom img{display:block;max-width:none;width:min(220vw,2400px);margin:auto}
.zoom.on{display:block}
.foot{margin-top:16px;font:500 12px/1.5 "Inter",sans-serif;color:rgba(222,234,230,.55)}
</style></head><body>
<div class="wrap">
<div class="top"><a class="back" href="../">‹ GARAGE ONE</a></div>
<div class="ttl">Wire It Up &amp; Fire It<small>1972 Olds 442 · Rocket 350 · step by step with voice</small></div>
<div class="bar"><i id="pbar"></i></div>
<div class="grid">
<nav class="side plate" id="side" aria-label="Steps"></nav>
<main class="main plate">
<div class="kick"><span id="kb"></span><span id="kn"></span></div>
<h1 class="st" id="st"></h1>
<div class="voice"><button class="play" id="pl" aria-label="Play this step">▶</button>
<div class="vbody"><div class="lab">Voice for this step</div><div class="scrub" id="scr"><i id="sbar"></i></div><div class="tm" id="tm">0:00</div></div>
<label class="auto"><input type="checkbox" id="auto"> Auto-next</label></div>
<div class="txt" id="tx"></div>
<div class="chips" id="chips"></div>
<div class="sec"><span>Your car · your photos</span></div>
<div class="pics" id="real"></div>
<div class="sec"><span>The book + marked-up maps</span></div>
<div class="pics" id="pics"></div>
<div class="sec"><span>On the 3D model of your engine bay</span><a id="open3d" href="../world/">Open full 3D ›</a></div>
<div class="m3d" id="m3d"><canvas id="cv"></canvas><div class="ld" id="ld"><div>Your 442's engine bay in 3D (inches, built from the books)<br><button class="btn go" id="load3d">Show it in 3D</button></div></div><div class="hint">Drag to turn · pinch to zoom</div></div>
<div class="lit" id="lit"></div>
<div class="foot">Book pages: 1972 Oldsmobile Chassis Service / Assembly Manual, 1972 GM wiring pages, Chilton, Holley 0-80457S manual. Photos: Billy's own engine bay. Full guide: <a href="../guides/442_Wire_It_Up_and_Fire_It.pdf">PDF</a> · <a href="../guides/442_Wire_It_Up_and_Fire_It_voice.mp3">full 18-min voice track</a>.</div>
</main></div></div>
<div class="nav"><div class="in"><button class="btn" id="pv">‹ Back</button><button class="btn dn" id="dn">✓ Done</button><button class="btn go" id="nx">Next step ›</button></div></div>
<div class="zoom" id="zm"><img alt=""></div>
<audio id="au" preload="metadata"></audio>
<script>
const B=__B__, S=__S__;
const $=id=>document.getElementById(id), au=$('au');
let cur=0, done={};
try{done=JSON.parse(localStorage.getItem('w442done')||'{}');cur=+localStorage.getItem('w442cur')||0}catch(e){}
try{$('auto').checked=localStorage.getItem('w442auto')==='1'}catch(e){}
const save=()=>{try{localStorage.setItem('w442done',JSON.stringify(done));localStorage.setItem('w442cur',cur);localStorage.setItem('w442auto',$('auto').checked?'1':'0')}catch(e){}};
const lab=f=>f.startsWith('photo')?'Your car':f.startsWith('gm')?'GM factory book':f.startsWith('chilton')?'Chilton':f.startsWith('holley')?'Holley manual':'';
function side(){let h='',lb=-1;S.forEach((s,i)=>{if(s.b!==lb){h+=`<div class="blk">${s.b?'Block '+s.b+' · ':''}${B[s.b]}</div>`;lb=s.b}
h+=`<button class="si${i===cur?' on':''}${done[i]?' done':''}" data-i="${i}"><b>${i+1}</b>${s.t}</button>`});$('side').innerHTML=h;
$('side').querySelectorAll('.si').forEach(e=>e.onclick=()=>go(+e.dataset.i,true))}
function go(i,play){cur=Math.max(0,Math.min(S.length-1,i));const s=S[cur];
$('kb').textContent=(s.b?'Block '+s.b+' · ':'')+B[s.b];$('kn').textContent='Step '+(cur+1)+' of '+S.length;$('st').textContent=s.t;
$('real').innerHTML=s.real.map((r,k)=>`<figure class="real${k===0?' lead':''}" data-z="${r.z}"><img src="${r.s}" alt="${r.c}" loading="lazy"><figcaption>📷 ${r.c}</figcaption></figure>`).join('');
$('pics').innerHTML=s.img.map(f=>`<figure data-z="img/${f}"><img src="img/${f}" alt="${lab(f)}: ${s.t}" loading="lazy"><figcaption>${lab(f)}</figcaption></figure>`).join('');
document.querySelectorAll('#real figure,#pics figure').forEach(fg=>fg.onclick=()=>{$('zm').querySelector('img').src=fg.dataset.z;$('zm').classList.add('on')});
$('open3d').href='../world/#part='+encodeURIComponent(s.parts[0]);lit3d(s.parts);
$('tx').innerHTML=s.h;
$('chips').innerHTML=(s.tools?`<div class="chip tool"><i>Tools</i>${s.tools}</div>`:'')+(s.chk?`<div class="chip chk"><i>Check</i>${s.chk}</div>`:'');
$('pv').disabled=cur===0;$('nx').textContent=cur===S.length-1?'Finished ✓':'Next step ›';$('dn').classList.toggle('on',!!done[cur]);
au.src='audio/s'+String(cur+1).padStart(2,'0')+'.mp3';$('sbar').style.width='0';$('tm').textContent='0:00';$('pl').classList.remove('on');$('pl').textContent='▶';
$('pbar').style.width=(Object.keys(done).length/S.length*100)+'%';side();save();
const on=$('side').querySelector('.si.on');if(on&&innerWidth>860)on.scrollIntoView({block:'nearest'});
if(play){au.play().catch(()=>{})}window.scrollTo({top:0,behavior:'smooth'})}
const fmt=t=>Math.floor(t/60)+':'+String(Math.floor(t%60)).padStart(2,'0');
au.ontimeupdate=()=>{if(au.duration){$('sbar').style.width=(au.currentTime/au.duration*100)+'%';$('tm').textContent=fmt(au.currentTime)+' / '+fmt(au.duration)}};
au.onplay=()=>{$('pl').classList.add('on');$('pl').textContent='❚❚'};au.onpause=()=>{$('pl').classList.remove('on');$('pl').textContent='▶'};
au.onended=()=>{if($('auto').checked&&cur<S.length-1)go(cur+1,true)};
$('pl').onclick=()=>au.paused?au.play().catch(()=>{}):au.pause();
$('scr').onclick=e=>{if(au.duration){const r=e.currentTarget.getBoundingClientRect();au.currentTime=(e.clientX-r.left)/r.width*au.duration}};
$('auto').onchange=save;
$('pv').onclick=()=>go(cur-1,!au.paused);
$('nx').onclick=()=>{done[cur]=1;go(cur+1,!au.paused||$('auto').checked)};
$('dn').onclick=()=>{done[cur]?delete done[cur]:done[cur]=1;go(cur,false)};
$('zm').onclick=()=>$('zm').classList.remove('on');
document.onkeydown=e=>{if(e.key==='ArrowRight')$('nx').click();if(e.key==='ArrowLeft')$('pv').click();if(e.key===' '&&e.target.tagName!=='INPUT'){e.preventDefault();$('pl').click()}};
let T=null,names={};
function lit3d(ids){
  $('lit').innerHTML=ids.map(i=>`<span data-p="${i}">${names[i]||i.replace(/_/g,' ')}</span>`).join('');
  $('lit').querySelectorAll('span').forEach(e=>e.onclick=()=>location.href='../world/#part='+encodeURIComponent(e.dataset.p));
  if(T)T.show(ids)}
fetch('../world/world_report.json').then(r=>r.json()).then(j=>{j.parts.forEach(p=>names[p.id]=p.name);lit3d(S[cur].parts)}).catch(()=>{});
function load3d(){if(T||window.__l3)return;window.__l3=1;$('ld').innerHTML='<div>Loading your engine bay…</div>';
 const add=src=>new Promise((ok,no)=>{const e=document.createElement('script');e.src=src;e.onload=ok;e.onerror=no;document.head.appendChild(e)});
 add('https://cdnjs.cloudflare.com/ajax/libs/three.js/r128/three.min.js').then(()=>Promise.all([add('https://cdn.jsdelivr.net/npm/three@0.128.0/examples/js/loaders/GLTFLoader.js'),add('https://cdn.jsdelivr.net/npm/three@0.128.0/examples/js/controls/OrbitControls.js')])).then(()=>{
  const cv=$('cv'),R=new THREE.WebGLRenderer({canvas:cv,antialias:true,alpha:true});R.setPixelRatio(Math.min(2,devicePixelRatio));R.outputEncoding=THREE.sRGBEncoding;
  const sc=new THREE.Scene(),cam=new THREE.PerspectiveCamera(40,1,.005,100);
  sc.add(new THREE.HemisphereLight(0xdff7ef,0x0b0d10,1.1));const dl=new THREE.DirectionalLight(0xffffff,.9);dl.position.set(20,40,30);sc.add(dl);
  const ctl=new THREE.OrbitControls(cam,cv);ctl.enableDamping=false;
  const draw=()=>R.render(sc,cam);ctl.addEventListener('change',draw);
  const size=()=>{const w=cv.clientWidth,h=cv.clientHeight;R.setSize(w,h,false);cam.aspect=w/h;cam.updateProjectionMatrix();draw()};addEventListener('resize',size);
  new THREE.GLTFLoader().load('../world/world_skinned.glb',g=>{sc.add(g.scene);const meshes=[];
   g.scene.traverse(o=>{if(/^fig27_/.test(o.name))o.visible=false;if(o.isMesh){o.material=o.material.clone();o.userData.base=o.material.color.clone();meshes.push(o)}});
   const owner=o=>{while(o&&o.parent&&!names[o.name]&&o.parent!==g.scene)o=o.parent;return o.name};
   $('ld').remove();size();
   T={show(ids){const set=new Set(ids),box=new THREE.Box3();let hit=false;
     meshes.forEach(m=>{let o=m,on=false;while(o){if(set.has(o.name)){on=true;break}o=o.parent}
      const mt=m.material;if(on){mt.transparent=false;mt.opacity=1;mt.color.copy(m.userData.base);mt.emissive&&mt.emissive.set(0x1fbf98);mt.emissiveIntensity=.55;box.expandByObject(m);hit=true}
      else{mt.transparent=true;mt.opacity=.13;mt.color.set(0x7b8791);mt.emissive&&mt.emissive.set(0x000000);mt.depthWrite=false}});
     if(!hit)box.setFromObject(g.scene);const c=box.getCenter(new THREE.Vector3()),r=Math.max(.35,box.getSize(new THREE.Vector3()).length()*1.15);
     ctl.target.copy(c);cam.position.set(c.x+r*.35,c.y+r*.75,c.z+r*1.25);cam.near=.005;cam.far=100;cam.updateProjectionMatrix();ctl.update();draw()}};
   T.show(S[cur].parts)},undefined,()=>{const l=document.createElement('div');l.className='ld';l.textContent='3D model did not load. Open the full 3D page instead.';$('m3d').appendChild(l)})
 }).catch(()=>{$('ld').innerHTML='<div>3D could not load here.</div>'})}
$('load3d').onclick=load3d;
if(innerWidth>860)setTimeout(load3d,700);
go(cur,false);
</script></body></html>'''
html=html.replace('__B__',json.dumps(B)).replace('__S__',json.dumps(data))
open('/home/claude/b442/app/index.html','w').write(html)
print(len(html))
