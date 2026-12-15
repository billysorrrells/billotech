/* Billo Soul v3.2 candidate: shared Web Audio graph, no external dependencies.
   Sample peak is NOT true peak. No claims of BS.1770 compliance. */
(function(root){
"use strict";
const defaults={sat:0,warmth:50,eqLow:0,eqMid:0,eqPres:0,eqAir:0,cThresh:-18,cRatio:2,cAttack:12,cRel:38,delay:0,reverb:0,width:50};
function number(x,d,lo,hi){return typeof x==="number"&&Number.isFinite(x)?Math.max(lo,Math.min(hi,x)):d}
function settings(raw={}){const v=(k,l,h)=>number(raw[k],defaults[k],l,h);return {sat:v("sat",0,100),warmth:v("warmth",0,100),eqLow:v("eqLow",-18,18),eqMid:v("eqMid",-18,18),eqPres:v("eqPres",-18,18),eqAir:v("eqAir",-18,18),cThresh:v("cThresh",-60,0),cRatio:v("cRatio",1,20),cAttack:v("cAttack",1,100),cRel:v("cRel",1,100),delay:v("delay",0,100),reverb:v("reverb",0,100),width:v("width",0,100),bypass:raw.bypass===true}}
function impulse(ctx,seconds=2.2){let seed=173205;const b=ctx.createBuffer(2,Math.floor(ctx.sampleRate*seconds),ctx.sampleRate);for(let c=0;c<2;c++){const a=b.getChannelData(c);for(let i=0;i<a.length;i++){seed=(Math.imul(seed,1664525)+1013904223)>>>0;a[i]=(seed/4294967296*2-1)*Math.pow(1-i/a.length,2.6)}}return b}
function curve(amount){const n=4096, a=new Float32Array(n), d=1+amount/25;for(let i=0;i<n;i++){const x=i*2/(n-1)-1;a[i]=amount===0?x:Math.tanh(d*x)/d}return a}
function graph(ctx,source,dest){
 const gain=()=>ctx.createGain(),eq=(type,f)=>{const n=ctx.createBiquadFilter();n.type=type;n.frequency.value=Math.min(f,ctx.sampleRate*.45);n.Q.value=1;return n};
 const warm=eq("lowshelf",320),low=eq("lowshelf",180),mid=eq("peaking",900),pres=eq("peaking",3000),air=eq("highshelf",9000);
 const comp=ctx.createDynamicsCompressor(),shape=ctx.createWaveShaper(),effect=gain(),dry=gain(),wet=gain(),sum=gain(),master=gain(),lim=ctx.createDynamicsCompressor(),del=ctx.createDelay(1),dg=gain(),fb=gain(),conv=ctx.createConvolver(),rg=gain();
 shape.oversample="2x";del.delayTime.value=.22;fb.gain.value=.28;conv.buffer=impulse(ctx);
 lim.threshold.value=-3;lim.knee.value=0;lim.ratio.value=20;lim.attack.value=.002;lim.release.value=.08;master.gain.value=.8;
 const input=ctx.createAnalyser(),output=ctx.createAnalyser();input.fftSize=2048;output.fftSize=2048;
 // Explicit stereo upmix before the width matrix, including mono sources.
 const stereo=gain();stereo.channelCount=2;stereo.channelCountMode="explicit";stereo.channelInterpretation="speakers";
 const split=ctx.createChannelSplitter(2),merge=ctx.createChannelMerger(2),ll=gain(),lr=gain(),rl=gain(),rr=gain();
 source.connect(input);source.connect(dry);dry.connect(sum);
 source.connect(warm);warm.connect(low);low.connect(mid);mid.connect(pres);pres.connect(air);air.connect(comp);comp.connect(shape);shape.connect(effect);
 shape.connect(del);del.connect(dg);dg.connect(effect);del.connect(fb);fb.connect(del);shape.connect(conv);conv.connect(rg);rg.connect(effect);
 effect.connect(stereo);stereo.connect(split);split.connect(ll,0);split.connect(lr,0);split.connect(rl,1);split.connect(rr,1);ll.connect(merge,0,0);rl.connect(merge,0,0);lr.connect(merge,0,1);rr.connect(merge,0,1);
 merge.connect(master);master.connect(lim);lim.connect(wet);wet.connect(sum);sum.connect(output);output.connect(dest);
 let lastSat=null,first=true;
 function set(raw){const p=settings(raw),now=ctx.currentTime;
 const put=(param,v)=>{if(first||ctx.constructor.name==="OfflineAudioContext"){param.value=v}else{param.cancelScheduledValues(now);param.setTargetAtTime(v,now,.015)}};
 put(warm.gain,(p.warmth-50)*.12);put(low.gain,p.eqLow);put(mid.gain,p.eqMid);put(pres.gain,p.eqPres);put(air.gain,p.eqAir);
 put(comp.threshold,p.cThresh);put(comp.ratio,p.cRatio);put(comp.attack,p.cAttack/1000);put(comp.release,p.cRel/100);
 if(lastSat!==p.sat){shape.curve=curve(p.sat);lastSat=p.sat}
 put(dg.gain,p.delay/100*.65);put(rg.gain,p.reverb/100*.65);
 const w=p.width/50;put(ll.gain,(1+w)/2);put(rr.gain,(1+w)/2);put(lr.gain,(1-w)/2);put(rl.gain,(1-w)/2);
 put(dry.gain,p.bypass?1:0);put(wet.gain,p.bypass?0:1);first=false;return p}
 set(defaults);return {set,input,output,comp,lim,eq:[warm,low,mid,pres,air]}
}
function stats(data){let ss=0,peak=0;for(const v of data){if(!Number.isFinite(v))throw Error("Non-finite audio");ss+=v*v;peak=Math.max(peak,Math.abs(v))}const db=x=>x>0?20*Math.log10(x):-Infinity;return {peak,peakDb:db(peak),rmsDb:db(Math.sqrt(ss/Math.max(1,data.length)))}}
function wav(buffer,ceiling=.891250938){let peak=0;const n=buffer.length,c=buffer.numberOfChannels,sr=buffer.sampleRate;const ch=Array.from({length:c},(_,i)=>buffer.getChannelData(i));for(const x of ch)peak=Math.max(peak,stats(x).peak);const scale=peak>ceiling?ceiling/peak:1;const b=new ArrayBuffer(44+n*c*2),v=new DataView(b);const str=(p,s)=>{for(let i=0;i<s.length;i++)v.setUint8(p+i,s.charCodeAt(i))};str(0,"RIFF");v.setUint32(4,b.byteLength-8,true);str(8,"WAVE");str(12,"fmt ");v.setUint32(16,16,true);v.setUint16(20,1,true);v.setUint16(22,c,true);v.setUint32(24,sr,true);v.setUint32(28,sr*c*2,true);v.setUint16(32,c*2,true);v.setUint16(34,16,true);str(36,"data");v.setUint32(40,n*c*2,true);let p=44;for(let i=0;i<n;i++)for(let j=0;j<c;j++){const x=Math.max(-1,Math.min(1,ch[j][i]*scale));v.setInt16(p,Math.round(x<0?x*32768:x*32767),true);p+=2}return {bytes:b,scale,peakDb:peak?20*Math.log10(peak*scale):-Infinity}}
async function render(buffer,raw){const p=settings(raw),sr=buffer.sampleRate,tail=p.bypass?0:(p.reverb>0?2.3:p.delay>0?2:0);if(buffer.duration>600)throw Error("Preview renderer supports up to 10 minutes. Split long sets for now.");const ctx=new OfflineAudioContext(2,buffer.length+Math.ceil(sr*tail),sr),src=ctx.createBufferSource();src.buffer=buffer;graph(ctx,src,ctx.destination).set(p);src.start();return ctx.startRendering()}
root.BilloEngine=Object.freeze({settings,graph,stats,wav,render,defaults});
})(globalThis);
