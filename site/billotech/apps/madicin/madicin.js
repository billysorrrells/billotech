/* ============================================================
   MADICIN ONE 2.0 — engine + interface
   Audio graph, metering, drawing, transport, session notes.
   No framework, no build step.
   ============================================================ */
{
const $ = s => document.querySelector(s);
const $$ = s => [...document.querySelectorAll(s)];
const db2 = x => Math.pow(10, x / 20);
const lin2db = x => (x > 0 ? 20 * Math.log10(x) : -Infinity);
const reduceMotion = matchMedia('(prefers-reduced-motion: reduce)').matches;
const fmtTime = s => {
  if (!isFinite(s) || s < 0) s = 0;
  const m = Math.floor(s / 60), r = s - m * 60;
  return m + ':' + (r < 10 ? '0' : '') + r.toFixed(1);
};
const clamp = (v, a, b) => Math.max(a, Math.min(b, v));

/* ---------------- parameters ---------------- */
const SECTIONS = [
  ['eq', 'Tone EQ', 'EQ'], ['fet', 'FET Comp', 'FET'], ['opto', 'Opto Leveler', 'OPTO'],
  ['sat', 'Saturation', 'SAT'], ['space', 'Space', 'SPACE'], ['air', 'Air', 'AIR'], ['master', 'Master Bus', 'BUS']
];
const P = {
  inGain: ['eq', 'Input', -24, 24, 0, 'dB'], hpf: ['eq', 'HPF', 20, 400, 80, 'Hz', 1], low: ['eq', 'Low 120', -12, 12, 0, 'dB'],
  mid: ['eq', 'Mid', -12, 12, 0, 'dB'], midF: ['eq', 'Mid Hz', 200, 5000, 1000, 'Hz', 1], pres: ['eq', 'Presence', -12, 12, 0, 'dB'],
  air: ['eq', 'Air 12k', -12, 12, 0, 'dB'], deess: ['eq', 'De-ess', 0, 12, 0, 'dB'],
  fetThr: ['fet', 'Input', -60, 0, -18, 'dB'], fetRatio: ['fet', 'Ratio', 2, 20, 4, ':1'], fetAtk: ['fet', 'Attack', 0.1, 50, 2, 'ms', 1],
  fetRel: ['fet', 'Release', 20, 1000, 120, 'ms', 1], fetGain: ['fet', 'Output', 0, 24, 3, 'dB'], fetMix: ['fet', 'Mix', 0, 100, 100, '%'],
  optoThr: ['opto', 'Peak red.', -60, 0, -14, 'dB'], optoGain: ['opto', 'Gain', 0, 24, 2, 'dB'],
  satDrive: ['sat', 'Drive', 0, 36, 6, 'dB'], satMix: ['sat', 'Mix', 0, 100, 40, '%'], satTrim: ['sat', 'Trim', -12, 6, -2, 'dB'],
  verbMix: ['space', 'Verb', 0, 100, 15, '%'], verbDecay: ['space', 'Decay', 0.3, 8, 2.2, 's'], verbPre: ['space', 'Pre-dly', 0, 150, 20, 'ms'],
  verbDamp: ['space', 'Damp', 1000, 16000, 8000, 'Hz', 1], dlyMix: ['space', 'Delay', 0, 100, 0, '%'], dlyTime: ['space', 'Time', 20, 1000, 375, 'ms', 1], dlyFb: ['space', 'Feedback', 0, 90, 30, '%'],
  airGain: ['air', 'Shelf', 0, 12, 0, 'dB'], shimmer: ['air', 'Shimmer', 0, 100, 0, '%'],
  airTone: ['air', 'Freq', 3000, 16000, 9000, 'Hz', 1], airMix: ['air', 'Mix', 0, 100, 100, '%'],
  glueThr: ['master', 'Glue', -40, 0, -10, 'dB'], glueRatio: ['master', 'Ratio', 1.5, 10, 2, ':1'], tilt: ['master', 'Tilt', -6, 6, 0, 'dB'],
  width: ['master', 'Width', 0, 200, 100, '%'], limDrive: ['master', 'Limit drv', 0, 18, 3, 'dB'], ceiling: ['master', 'Ceiling', -3, 0, -1, 'dB'], out: ['master', 'Output', -24, 6, 0, 'dB']
};
const SEL = { satMode: ['sat', ['Tape', 'Tube', 'Transformer'], 'Tape'], verbType: ['space', ['Plate', 'Hall', 'Chamber'], 'Plate'] };
const S = {}; for (const k in P) S[k] = P[k][4]; for (const k in SEL) S[k] = SEL[k][2];
const ON = { eq: true, fet: true, opto: true, sat: true, space: true, air: true, master: true };
const DEFAULTS = { ...S }, ONDEF = { ...ON };

const GROUPS = {
  eq: [['', ['inGain', 'hpf', 'low', 'mid', 'midF', 'pres', 'air', 'deess']]],
  fet: [['', ['fetThr', 'fetRatio', 'fetAtk', 'fetRel', 'fetGain', 'fetMix']]],
  opto: [['', ['optoThr', 'optoGain']]],
  sat: [['', ['satDrive', 'satMix', 'satTrim']]],
  space: [['Reverb', ['verbMix', 'verbDecay', 'verbPre', 'verbDamp']], ['Delay', ['dlyMix', 'dlyTime', 'dlyFb']]],
  air: [['', ['airGain', 'airTone', 'shimmer', 'airMix']]],
  master: [['Glue', ['glueThr', 'glueRatio']], ['Tone / width', ['tilt', 'width']], ['Limiter', ['limDrive', 'ceiling', 'out']]]
};
const HASGR = { fet: 1, opto: 1, master: 1 };
const MODNAME = {}; SECTIONS.forEach(([id, t]) => MODNAME[id] = t);

const PRESETS = {
  'Init': {},
  'Vocal — Mariah-style Whistle Air': { hpf: 100, low: -1, mid: -2, midF: 400, pres: 2, air: 5, deess: 5, fetThr: -20, fetRatio: 4, fetAtk: 1, fetRel: 80, fetGain: 4, optoThr: -16, optoGain: 3, satMode: 'Tube', satDrive: 4, satMix: 25, verbType: 'Plate', verbMix: 22, verbDecay: 2.4, verbPre: 30, verbDamp: 9000, dlyMix: 12, dlyTime: 400, dlyFb: 25, glueThr: -8, tilt: 1, width: 110 },
  'Vocal — Beyoncé-style Power Belt': { hpf: 90, mid: -2.5, midF: 350, pres: 3.5, air: 3, deess: 6, fetThr: -24, fetRatio: 8, fetAtk: 0.5, fetRel: 60, fetGain: 6, optoThr: -12, optoGain: 2, satMode: 'Tape', satDrive: 8, satMix: 35, verbType: 'Plate', verbMix: 15, verbDecay: 1.6, verbPre: 25, dlyMix: 8, dlyTime: 300, dlyFb: 20 },
  'Vocal — Rihanna-style Island Bright': { hpf: 120, mid: 1.5, midF: 1800, pres: 4, air: 4, deess: 6, fetThr: -22, fetRatio: 6, fetAtk: 2, fetRel: 100, fetGain: 4, optoThr: -14, satMode: 'Transformer', satDrive: 10, satMix: 30, verbType: 'Chamber', verbMix: 14, verbDecay: 1.4, dlyMix: 18, dlyTime: 333, dlyFb: 35 },
  'Vocal — Chris Brown-style Glossy Stack': { hpf: 110, low: -2, mid: -3, midF: 500, pres: 3, air: 6, deess: 7, fetThr: -26, fetRatio: 6, fetAtk: 0.8, fetRel: 70, fetGain: 5, optoThr: -14, satMode: 'Tape', satDrive: 5, satMix: 20, verbType: 'Plate', verbMix: 20, verbDecay: 2, dlyMix: 15, dlyTime: 250, dlyFb: 28, width: 120 },
  'Vocal — Tory Lanez-style Velvet Melodic': { hpf: 90, low: 1, mid: -2, midF: 600, pres: 2, air: 4, deess: 5, fetThr: -20, fetRatio: 4, fetAtk: 3, fetRel: 150, fetGain: 3, optoThr: -16, satMode: 'Tube', satDrive: 9, satMix: 30, verbType: 'Hall', verbMix: 25, verbDecay: 3.2, verbPre: 40, verbDamp: 6000, dlyMix: 22, dlyTime: 450, dlyFb: 40 },
  'Vocal — The Weeknd-style 80s Halo': { hpf: 100, mid: -2, midF: 450, pres: 2.5, air: 5, deess: 5, fetThr: -22, fetRatio: 4, fetAtk: 1.5, fetRel: 100, fetGain: 4, optoThr: -14, satMode: 'Tape', satDrive: 6, satMix: 25, verbType: 'Hall', verbMix: 32, verbDecay: 4.5, verbPre: 35, verbDamp: 8000, dlyMix: 25, dlyTime: 375, dlyFb: 45, width: 130 },
  'Guitar — Clean Squeeze': { hpf: 80, mid: 2, midF: 900, pres: 2, air: 1, fetThr: -26, fetRatio: 8, fetAtk: 5, fetRel: 150, fetGain: 5, fetMix: 70, opto: false, satMode: 'Tube', satDrive: 6, satMix: 30, verbType: 'Plate', verbMix: 10, verbDecay: 1.2 },
  'Guitar — Crunch Glue': { hpf: 90, low: -1, mid: 2.5, midF: 1400, pres: 1.5, fetThr: -20, fetRatio: 4, fetAtk: 10, fetRel: 200, fetGain: 3, fetMix: 60, satMode: 'Tape', satDrive: 18, satMix: 60, satTrim: -6, verbType: 'Chamber', verbMix: 8 },
  'Master — Warm Analog': { hpf: 25, low: 1, air: 1.5, fet: false, opto: false, space: false, satMode: 'Tape', satDrive: 4, satMix: 30, glueThr: -14, glueRatio: 2, tilt: 0.5, width: 105, limDrive: 5, ceiling: -1 },
  'Master — Radio Loud': { hpf: 28, low: 1.5, air: 2, fet: false, opto: false, space: false, satMode: 'Tape', satDrive: 6, satMix: 40, glueThr: -16, glueRatio: 3, limDrive: 9, ceiling: -0.8 },
  'Master — Wide Air': { hpf: 25, air: 3, fet: false, opto: false, space: false, satDrive: 3, satMix: 20, glueThr: -12, tilt: 1, width: 135, limDrive: 5, ceiling: -1 }
};
let custom = {};
try { custom = JSON.parse(localStorage.getItem('madicin.custom') || '{}') || {}; } catch (e) { custom = {}; }
const allPresets = () => ({ ...PRESETS, ...custom });

let curPreset = 'Vocal — The Weeknd-style 80s Halo';
let presetSnapshot = '';
let dirty = false;

/* ---------------- persistence ---------------- */
const LS = {
  get(k, d) { try { const v = localStorage.getItem(k); return v == null ? d : JSON.parse(v); } catch (e) { return d; } },
  set(k, v) { try { localStorage.setItem(k, JSON.stringify(v)); } catch (e) { } }
};
let saveTimer = null;
function saveState() {
  clearTimeout(saveTimer);
  saveTimer = setTimeout(() => {
    LS.set('madicin.state', { S, ON, skin: document.body.dataset.skin, preset: curPreset });
  }, 250);
}
function restoreState() {
  const st = LS.get('madicin.state', null);
  if (!st) return false;
  if (st.S) for (const k in S) if (k in st.S && isFinite(+st.S[k])) S[k] = clamp(+st.S[k], P[k][2], P[k][3]);
  for (const k in SEL) if (st.S && SEL[k][1].includes(st.S[k])) S[k] = st.S[k];
  if (st.ON) for (const k in ON) if (k in st.ON) ON[k] = !!st.ON[k];
  if (st.skin && ['classic', 'wood', 'chrome', 'eric'].includes(st.skin)) setSkin(st.skin, false);
  if (st.preset && allPresets()[st.preset]) { curPreset = st.preset; $('#preset').value = curPreset; }
  return true;
}

/* ---------------- audio graph ---------------- */
let ctx, N = {}, buf = null, src = null, playing = false, bypassAll = false, irTimer = null;
let playOffset = 0, playStart = 0, peaks = null, printTimer = null;

function curve(mode, drive) {
  const n = 4096, c = new Float32Array(n), k = db2(drive);
  for (let i = 0; i < n; i++) {
    const x = i / (n - 1) * 2 - 1; let y;
    if (mode === 'Tube') y = Math.tanh(k * (x + 0.18 * x * x));
    else if (mode === 'Transformer') { const z = k * x; y = z / (1 + Math.abs(z)) * 1.2; }
    else y = Math.tanh(k * x);
    c[i] = y / Math.max(1, Math.tanh(k));
  }
  return c;
}
function clipCurve(ceil) {
  const n = 2048, c = new Float32Array(n), a = db2(ceil);
  for (let i = 0; i < n; i++) c[i] = clamp(i / (n - 1) * 2 - 1, -a, a);
  return c;
}
function makeIR() {
  let seed = 987654321;
  const rnd = () => ((seed = (seed * 1664525 + 1013904223) >>> 0) / 4294967296);
  const sr = ctx.sampleRate, d = S.verbDecay, type = S.verbType;
  const len = Math.floor(sr * Math.min(8, d * 1.2)), ir = ctx.createBuffer(2, len, sr);
  const dens = type === 'Plate' ? 1 : type === 'Hall' ? 0.85 : 0.7;
  for (let ch = 0; ch < 2; ch++) {
    const o = ir.getChannelData(ch); let lp = 0;
    for (let i = 0; i < len; i++) {
      const t = i / sr, env = Math.exp(-6.9 * t / d);
      const damp = Math.min(.98, (1 - S.verbDamp / 20000) * (0.3 + t / d));
      const n = (rnd() * 2 - 1) * (rnd() < dens ? 1 : 0.2);
      lp = lp * damp + n * (1 - damp);
      const early = type === 'Chamber' && t < 0.06 && rnd() < .01 ? 2 : 0;
      o[i] = (lp + early) * env;
    }
  }
  N.verb.buffer = ir;
}
const g = (v = 1) => { const x = ctx.createGain(); x.gain.value = v; return x; };
function bq(type, f, q = 0.707, gain = 0) {
  const b = ctx.createBiquadFilter(); b.type = type; b.frequency.value = f; b.Q.value = q; b.gain.value = gain; return b;
}
const comp = () => ctx.createDynamicsCompressor();
function section(name, first, last) {
  const i = g(), w = g(), d = g(0), o = g();
  i.connect(first); last.connect(w); w.connect(o); i.connect(d); d.connect(o);
  N[name] = { i, w, d, o }; return N[name];
}
function build() {
  ctx = new (window.AudioContext || window.webkitAudioContext)();
  N.src = g(); N.in = g(); N.byp = g(0); N.out = g();

  N.hpf = bq('highpass', 80, 0.6); N.lo = bq('lowshelf', 120); N.md = bq('peaking', 1000, 0.9);
  N.pr = bq('peaking', 4500, 1); N.ai = bq('highshelf', 12000); N.ds = bq('peaking', 7000, 3);
  N.hpf.connect(N.lo); N.lo.connect(N.md); N.md.connect(N.pr); N.pr.connect(N.ai); N.ai.connect(N.ds);
  const eq = section('eq', N.hpf, N.ds);

  N.fc = comp(); N.fg = g(); N.fc.connect(N.fg);
  const fet = section('fet', N.fc, N.fg);
  fet.i.disconnect(fet.d);
  N.fdl = ctx.createDelay(0.05); N.fdl.delayTime.value = 0.006;
  fet.i.connect(N.fdl); N.fdl.connect(fet.d);

  N.oc = comp(); N.oc.ratio.value = 3; N.oc.attack.value = 0.01; N.oc.release.value = 0.5; N.oc.knee.value = 12;
  N.og = g(); N.oc.connect(N.og);
  const opto = section('opto', N.oc, N.og);

  N.sh = ctx.createWaveShaper(); N.sh.oversample = '4x';
  N.sl = bq('lowpass', 18000); N.st = g(); N.dc = bq('highpass', 12, 0.7);
  N.sh.connect(N.dc); N.dc.connect(N.sl); N.sl.connect(N.st);
  const sat = section('sat', N.sh, N.st);

  N.sp = g(); N.vs = g(); N.pre = ctx.createDelay(1); N.verb = ctx.createConvolver(); N.vr = g();
  N.sp.connect(N.vs); N.vs.connect(N.pre); N.pre.connect(N.verb); N.verb.connect(N.vr);
  N.dsnd = g(); N.dl = ctx.createDelay(2); N.dfb = g(); N.dlp = bq('lowpass', 6000); N.dr = g();
  N.sp.connect(N.dsnd); N.dsnd.connect(N.dl); N.dl.connect(N.dlp); N.dlp.connect(N.dfb); N.dfb.connect(N.dl); N.dlp.connect(N.dr);
  N.spOut = g(); N.sp.connect(N.spOut); N.vr.connect(N.spOut); N.dr.connect(N.spOut);

  /* AIR: high shelf + a high-band exciter (shimmer) blended against the dry */
  N.ahs = bq('highshelf', 9000, 0.7);
  const air = section('air', N.ahs, N.ahs);
  N.ahp = bq('highpass', 5200, 0.7);
  N.ash = ctx.createWaveShaper();
  N.exCurve = (() => {
    const n = 2048, c = new Float32Array(n);
    for (let i = 0; i < n; i++) {
      const x = i / (n - 1) * 2 - 1;
      c[i] = Math.tanh(2.4 * x) * 0.55;
    }
    return c;
  })();
  N.ash.curve = N.exCurve;
  N.ag = g(0);
  air.i.connect(N.ahp); N.ahp.connect(N.ash); N.ash.connect(N.ag); N.ag.connect(air.o);

  N.gc = comp(); N.gc.attack.value = 0.01; N.gc.release.value = 0.2; N.gc.knee.value = 6;
  N.tl = bq('lowshelf', 700); N.th = bq('highshelf', 700);
  N.split = ctx.createChannelSplitter(2); N.merge = ctx.createChannelMerger(2);
  N.ll = g(); N.lr = g(); N.rl = g(); N.rr = g();
  N.ld = g(); N.lim = comp(); N.lim.ratio.value = 20; N.lim.attack.value = 0.001; N.lim.release.value = 0.08; N.lim.knee.value = 0;
  N.clip = ctx.createWaveShaper(); N.og2 = g();
  N.gc.connect(N.tl); N.tl.connect(N.th); N.th.connect(N.split);
  N.split.connect(N.ll, 0); N.split.connect(N.lr, 0); N.split.connect(N.rl, 1); N.split.connect(N.rr, 1);
  N.ll.connect(N.merge, 0, 0); N.rl.connect(N.merge, 0, 0); N.lr.connect(N.merge, 0, 1); N.rr.connect(N.merge, 0, 1);
  N.merge.connect(N.ld); N.ld.connect(N.lim); N.lim.connect(N.og2); N.og2.connect(N.clip);
  const mst = section('master', N.gc, N.clip);
  N.mainG = g(); N.refG = g(0);

  /* chain: src → in → EQ → FET → Opto → Sat → Space → Master → output */
  N.src.connect(N.in); N.in.connect(eq.i);
  eq.o.connect(fet.i); fet.o.connect(opto.i); opto.o.connect(sat.i);
  sat.o.connect(N.sp); N.spOut.connect(air.i); air.o.connect(mst.i);
  mst.o.connect(N.mainG); N.mainG.connect(N.out); N.refG.connect(N.out);

  const tapA = n => { const a = ctx.createAnalyser(); a.fftSize = 1024; n.connect(a); return a; };
  N.mm = {};
  for (const s of ['eq', 'fet', 'opto', 'sat', 'air', 'master']) N.mm[s] = { i: tapA(N[s].i), o: tapA(N[s].o) };
  N.mm.space = { i: tapA(N.sp), o: tapA(N.spOut) };

  N.src.connect(N.byp); N.byp.connect(N.out); N.out.connect(ctx.destination);

  N.ms = ctx.createChannelSplitter(2); N.out.connect(N.ms);
  N.aL = ctx.createAnalyser(); N.aR = ctx.createAnalyser(); N.aL.fftSize = N.aR.fftSize = 2048;
  N.ms.connect(N.aL, 0); N.ms.connect(N.aR, 1);

  N.k1 = bq('highshelf', 1681, 0.707, 4); N.k2 = bq('highpass', 38, 0.5);
  N.out.connect(N.k1); N.k1.connect(N.k2);
  N.ks = ctx.createChannelSplitter(2); N.k2.connect(N.ks);
  N.kL = ctx.createAnalyser(); N.kR = ctx.createAnalyser(); N.kL.fftSize = N.kR.fftSize = 32768;
  N.ks.connect(N.kL, 0); N.ks.connect(N.kR, 1);

  N.spec = ctx.createAnalyser(); N.spec.fftSize = 4096; N.spec.smoothingTimeConstant = .8;
  N.out.connect(N.spec);

  N.tap = ctx.createScriptProcessor(4096, 2, 2);
  N.out.connect(N.tap); N.tap.connect(g(0)).connect(ctx.destination);
  N.tap.onaudioprocess = e => {
    if (!rec) return;
    rec.push([new Float32Array(e.inputBuffer.getChannelData(0)), new Float32Array(e.inputBuffer.getChannelData(1))]);
  };
  makeIR(); applyAll();
}
function setT(p, v) { p.setTargetAtTime(v, ctx.currentTime, 0.015); }
function applyAll() {
  if (!ctx) return;
  setT(N.in.gain, db2(S.inGain)); setT(N.hpf.frequency, S.hpf); setT(N.lo.gain, S.low);
  setT(N.md.gain, S.mid); setT(N.md.frequency, S.midF); setT(N.pr.gain, S.pres);
  setT(N.ai.gain, S.air); setT(N.ds.gain, -S.deess);
  setT(N.fc.threshold, S.fetThr); setT(N.fc.ratio, S.fetRatio);
  setT(N.fc.attack, S.fetAtk / 1000); setT(N.fc.release, S.fetRel / 1000); setT(N.fg.gain, db2(S.fetGain));
  setT(N.oc.threshold, S.optoThr); setT(N.og.gain, db2(S.optoGain));
  N.sh.curve = curve(S.satMode, S.satDrive);
  setT(N.sl.frequency, S.satMode === 'Tape' ? 14000 : 19000); setT(N.st.gain, db2(S.satTrim));
  setT(N.vr.gain, ON.space ? S.verbMix / 100 * 1.4 : 0); setT(N.pre.delayTime, S.verbPre / 1000);
  setT(N.dr.gain, ON.space ? S.dlyMix / 100 : 0); setT(N.dl.delayTime, S.dlyTime / 1000); setT(N.dfb.gain, S.dlyFb / 100);
  setT(N.gc.threshold, S.glueThr); setT(N.gc.ratio, S.glueRatio);
  setT(N.tl.gain, -S.tilt); setT(N.th.gain, S.tilt);
  const w = S.width / 100;
  setT(N.ll.gain, .5 * (1 + w)); setT(N.rr.gain, .5 * (1 + w)); setT(N.lr.gain, .5 * (1 - w)); setT(N.rl.gain, .5 * (1 - w));
  setT(N.ld.gain, db2(S.limDrive)); setT(N.lim.threshold, S.ceiling - 0.5);
  N.clip.curve = clipCurve(S.ceiling); setT(N.og2.gain, db2(S.out));
  setT(N.ahs.frequency, S.airTone);
  setT(N.ahs.gain, S.airGain);
  setT(N.ag.gain, S.shimmer / 100 * 0.7);
  const airMix = S.airMix / 100;
  setT(N.air.w.gain, ON.air ? airMix : 0);
  setT(N.air.d.gain, ON.air ? 1 - airMix : 1);
  const mix = { eq: 1, fet: S.fetMix / 100, opto: 1, sat: S.satMix / 100, master: 1 };
  for (const s in mix) { setT(N[s].w.gain, ON[s] ? mix[s] : 0); setT(N[s].d.gain, ON[s] ? 1 - mix[s] : 1); }
  setT(N.byp.gain, bypassAll ? 1 : 0);
  setT(N.in.gain, bypassAll ? 0 : db2(S.inGain));
  renderLay(); markDirty(); saveState();
}
function rebuildIR() { clearTimeout(irTimer); irTimer = setTimeout(() => ctx && makeIR(), 150); }

/* ---------------- formatting ---------------- */
function fmt(k, v) {
  const u = P[k][5];
  if (u === 'Hz') return v >= 1000 ? (v / 1000).toFixed(1) + 'k' : Math.round(v) + '';
  if (u === 'ms') return v < 10 ? v.toFixed(1) : Math.round(v) + '';
  if (u === ':1') return v.toFixed(1);
  if (u === 's') return v.toFixed(1) + 's';
  return (Math.abs(v) < 10 && u === 'dB' ? v.toFixed(1) : Math.round(v)) + '';
}
function unitOf(k) {
  const u = P[k][5];
  return u === '%' ? '%' : u === 'dB' ? ' dB' : u === 'Hz' ? ' Hz' : u === 'ms' ? ' ms' : '';
}
const norm = (k, v) => { const [, , a, b, , , lg] = P[k]; return lg ? Math.log(v / a) / Math.log(b / a) : (v - a) / (b - a); };
const denorm = (k, n) => { const [, , a, b, , , lg] = P[k]; n = clamp(n, 0, 1); return lg ? a * Math.pow(b / a, n) : a + (b - a) * n; };

/* ---------------- knobs ---------------- */
function knobSVG(n) {
  const a0 = -135, a = a0 + 270 * n, r = 27;
  const rad = x => (x - 90) * Math.PI / 180;
  const pt = (ang, rr) => [31 + rr * Math.cos(rad(ang)), 31 + rr * Math.sin(rad(ang))];
  const [x1, y1] = pt(a0, r), [x2, y2] = pt(a, r), large = (a - a0) > 180 ? 1 : 0;
  let ticks = '';
  for (let i = 0; i <= 10; i++) {
    const [tx, ty] = pt(a0 + 27 * i, 31), [ux, uy] = pt(a0 + 27 * i, 29);
    ticks += `<line x1="${tx.toFixed(1)}" y1="${ty.toFixed(1)}" x2="${ux.toFixed(1)}" y2="${uy.toFixed(1)}" stroke="var(--dim)" stroke-width="1" opacity=".55"/>`;
  }
  return `<svg viewBox="0 0 62 62" width="62" height="62" aria-hidden="true" focusable="false" style="position:absolute;inset:0">${ticks}
    <path d="M${x1} ${y1}A${r} ${r} 0 1 1 ${pt(135, r)[0]} ${pt(135, r)[1]}" fill="none" stroke="var(--ring)" stroke-width="3"/>
    ${n > 0.002 ? `<path d="M${x1} ${y1}A${r} ${r} 0 ${large} 1 ${x2.toFixed(2)} ${y2.toFixed(2)}" fill="none" stroke="var(--acc)" stroke-width="3" stroke-linecap="round"/>` : ''}</svg>
    <span aria-hidden="true" style="position:absolute;left:9px;top:9px;width:44px;height:44px;border-radius:50%;transform:rotate(${a}deg);background:radial-gradient(circle at 35% 30%,#5a5d63 0%,#2a2c31 45%,#111216 100%);box-shadow:inset 0 1px 1px #ffffff30,inset 0 -2px 3px #0008,0 3px 4px #000a;pointer-events:none"><span style="position:absolute;left:50%;top:4px;width:3px;height:13px;margin-left:-1.5px;border-radius:2px;background:var(--acc)"></span></span>`;
}
function drawKnob(k) {
  const el = $(`[data-k="${k}"]`); if (!el) return;
  const n = norm(k, S[k]);
  el.innerHTML = knobSVG(n);
  const val = fmt(k, S[k]) + unitOf(k);
  const label = MODNAME[P[k][0]] + ' ' + P[k][1];
  el.setAttribute('aria-valuenow', (+S[k]).toFixed(2));
  el.setAttribute('aria-valuemin', P[k][2]);
  el.setAttribute('aria-valuemax', P[k][3]);
  el.setAttribute('aria-valuetext', val);
  el.setAttribute('aria-label', label);
  el.title = `${P[k][1]} — ${val} · drag · shift = fine · double-click = reset`;
  const vEl = $('#v_' + k); if (vEl) vEl.textContent = val;
}
function buildRack() {
  $('#rack').innerHTML = SECTIONS.map(([id, title, abbr]) => {
    const sels = Object.keys(SEL).filter(k => SEL[k][0] === id)
      .map(k => `<label class="sr-only" for="sel_${k}">${k === 'satMode' ? 'Saturation model' : 'Reverb type'}</label>
        <select id="sel_${k}" data-sel="${k}">${SEL[k][1].map(o => `<option>${o}</option>`).join('')}</select>`).join('');
    const groups = GROUPS[id].map(([glab, keys]) => {
      const ks = keys.map(k => `<div class="k">
          <div class="knob" tabindex="0" role="slider" data-k="${k}"
               aria-valuemin="${P[k][2]}" aria-valuemax="${P[k][3]}" aria-label="${MODNAME[id]} ${P[k][1]}"></div>
          <span class="v" id="v_${k}"></span>
          <span class="lb">${P[k][1]}</span>
        </div>`).join('');
      return `<div class="grp">${glab ? `<span class="glab">${glab}</span>` : ''}<div class="knobs">${ks}</div></div>`;
    }).join('');
    const gr = HASGR[id]
      ? `<span class="mlab">GR</span><div class="mtr g"><i data-v="gr"></i></div><b data-t="gr">0.0</b>` : '';
    return `<section class="mod" data-mod="${id}" data-on="true" aria-labelledby="h_${id}">
      <div class="modhead">
        <h3 id="h_${id}">${title}<span>${abbr}</span></h3>
        <button class="pwr" type="button" data-pwr="${id}" aria-pressed="true" aria-label="Bypass ${title}"><span class="led" aria-hidden="true"></span><span class="pwtxt">ON</span></button>
      </div>
      ${sels}${groups}
      <canvas class="viz" data-viz="${id}" aria-hidden="true"></canvas>
      <div class="mm" data-mm="${id}" aria-hidden="true">
        <span class="mlab">IN</span><div class="mtr"><i data-v="in"></i></div><b data-t="in">−∞</b>
        <span class="mlab">OUT</span><div class="mtr"><i data-v="out"></i></div><b data-t="out">−∞</b>
        ${gr}
      </div>
    </section>`;
  }).join('') + `<a class="edition" href="eric-edition.html">
      <span class="ek">New · Eric Rashad Edition</span>
      <h3>Air<br>Plugin</h3>
      <p>Shimmer, air shelf and mix on a dedicated plate — the same stage that's now in the rack.</p>
      <span class="go">Open the plugin window →</span>
    </a>`;

  $$('.knob').forEach(el => {
    const k = el.dataset.k;
    let y0 = null, n0 = 0, moved = false;
    el.addEventListener('pointerdown', e => {
      el.setPointerCapture(e.pointerId); y0 = e.clientY; n0 = norm(k, S[k]); moved = false;
      el.focus({ preventScroll: true }); e.preventDefault();
    });
    el.addEventListener('pointermove', e => {
      if (y0 == null) return;
      const fine = e.shiftKey ? 0.25 : 1;
      const dn = (y0 - e.clientY) / 180 * fine;
      if (Math.abs(dn) > 0.0005) moved = true;
      setK(k, denorm(k, n0 + dn));
    });
    const end = () => { y0 = null; };
    el.addEventListener('pointerup', end);
    el.addEventListener('pointercancel', end);
    el.addEventListener('lostpointercapture', end);
    el.addEventListener('dblclick', () => setK(k, P[k][4]));
    el.addEventListener('wheel', e => {
      e.preventDefault();
      setK(k, denorm(k, norm(k, S[k]) - Math.sign(e.deltaY) * 0.02));
    }, { passive: false });
    el.addEventListener('keydown', e => {
      const step = e.shiftKey ? 0.004 : 0.02;
      const map = { ArrowUp: step, ArrowRight: step, ArrowDown: -step, ArrowLeft: -step };
      if (e.key in map) { e.preventDefault(); setK(k, denorm(k, norm(k, S[k]) + map[e.key])); }
      else if (e.key === 'PageUp') { e.preventDefault(); setK(k, denorm(k, norm(k, S[k]) + 0.1)); }
      else if (e.key === 'PageDown') { e.preventDefault(); setK(k, denorm(k, norm(k, S[k]) - 0.1)); }
      else if (e.key === 'Home') { e.preventDefault(); setK(k, P[k][2]); }
      else if (e.key === 'End') { e.preventDefault(); setK(k, P[k][3]); }
    });
  });
  $$('[data-sel]').forEach(el => el.addEventListener('change', () => {
    S[el.dataset.sel] = el.value;
    if (el.dataset.sel === 'verbType') rebuildIR();
    applyAll();
  }));
  $$('[data-pwr]').forEach(b => b.addEventListener('click', () => {
    const s = b.dataset.pwr; ON[s] = !ON[s];
    syncUI(); applyAll();
    status(`${MODNAME[s]} ${ON[s] ? 'in' : 'bypassed'}.`, 'ok');
  }));
  syncUI();
}
function setK(k, v) { S[k] = clamp(v, P[k][2], P[k][3]); drawKnob(k); if (k === 'verbDecay' || k === 'verbDamp') rebuildIR(); applyAll(); }
function syncUI() {
  for (const k in P) drawKnob(k);
  $$('[data-sel]').forEach(el => { el.value = S[el.dataset.sel]; });
  $$('[data-pwr]').forEach(b => {
    const on = ON[b.dataset.pwr];
    b.setAttribute('aria-pressed', String(on));
    b.querySelector('.pwtxt').textContent = on ? 'ON' : 'OFF';
    const mod = b.closest('.mod'); if (mod) mod.dataset.on = String(on);
  });
}
function markDirty() {
  const snap = JSON.stringify([S, ON]);
  dirty = snap !== presetSnapshot;
  const el = $('#edited');
  if (el) {
    const customName = !!custom[curPreset];
    el.hidden = !dirty || customName;
    el.dataset.on = String(dirty);
    el.title = dirty ? 'Settings differ from the preset — save them with Save preset (.json)' : '';
  }
}
function loadPreset(name, quiet) {
  const p = allPresets()[name] || {};
  for (const k in P) S[k] = P[k][4];
  for (const k in SEL) S[k] = SEL[k][2];
  for (const s in ON) ON[s] = true;
  for (const k in p) { if (k in ON) ON[k] = !!p[k]; else if (k in S) S[k] = p[k]; }
  curPreset = name;
  $('#preset').value = name;
  syncUI();
  if (ctx) makeIR();
  applyAll();
  presetSnapshot = JSON.stringify([S, ON]);
  markDirty();
  if (!quiet) status('Loaded ' + name, 'ok');
}
function fillPresets(keep) {
  const sel = $('#preset');
  const cur = keep || sel.value || curPreset;
  sel.replaceChildren(...Object.keys(allPresets()).map(n => {
    const o = document.createElement('option'); o.textContent = n; return o;
  }));
  if (cur && [...sel.options].some(o => o.textContent === cur)) sel.value = cur;
}

/* ---------------- status ---------------- */
function status(text, tone) {
  const el = $('#status');
  el.textContent = text;
  el.dataset.tone = tone || 'ok';
}
function reqStatus(text, tone) {
  const el = $('#reqStatus');
  el.textContent = text;
  el.dataset.tone = tone || 'ok';
}

/* ---------------- skins ---------------- */
function setSkin(name, announce) {
  document.body.dataset.skin = name;
  $$('[data-skin-btn]').forEach(b => b.setAttribute('aria-pressed', String(b.dataset.skinBtn === name)));
  memoTheme = null;
  if (ctx) { drawVU($('#vuL'), vu.L, 'L'); drawVU($('#vuR'), vu.R, 'R'); }
  saveState();
  if (announce) status('Faceplate: ' + name.charAt(0).toUpperCase() + name.slice(1), 'ok');
}
$$('[data-skin-btn]').forEach(b => b.addEventListener('click', () => setSkin(b.dataset.skinBtn, true)));

/* ---------------- theme memo ---------------- */
let memoTheme = null;
function theme() {
  if (memoTheme) return memoTheme;
  const cs = getComputedStyle(document.body);
  const v = n => cs.getPropertyValue(n).trim();
  memoTheme = {
    screen: v('--screen') || '#080706',
    ink: v('--screen-ink') || '#f7d9a0',
    dim: v('--screen-dim') || '#948a7a',
    acc: v('--acc') || '#f2a93b',
    wave: v('--wave') || '#f2a93b',
    mark: v('--mark') || '#ffb347',
    bad: v('--bad') || '#ff7a4d',
    face: v('--face2') || '#24211d'
  };
  return memoTheme;
}

/* ---------------- meter state ---------------- */
const vu = { L: { v: -20, peak: -60, hold: 0 }, R: { v: -20, peak: -60, hold: 0 } };
let td = null, tdR = null, kd = null, kdR = null, fd = null, mbuf = null;
const VU_ANCH = [[-20, 0], [-10, .20], [-7, .31], [-5, .43], [-3, .50], [-2, .57], [-1, .65], [0, .74], [1, .81], [2, .88], [3, 1]];
function vuFrac(db) {
  const d = clamp(db, -20, 3);
  for (let i = 1; i < VU_ANCH.length; i++) {
    const [d0, f0] = VU_ANCH[i - 1], [d1, f1] = VU_ANCH[i];
    if (d <= d1) return f0 + (f1 - f0) * ((d - d0) / (d1 - d0));
  }
  return 1;
}
const VU_SWEEP = 0.86; // radians each side of vertical

function drawVU(cv, m, label) {
  if (!cv) return;
  const W = cv.clientWidth, H = cv.clientHeight, d = devicePixelRatio || 1;
  if (!W || !H) return;
  if (cv.width !== Math.round(W * d)) { cv.width = Math.round(W * d); cv.height = Math.round(H * d); }
  const c = cv.getContext('2d');
  c.setTransform(d, 0, 0, d, 0, 0);
  c.clearRect(0, 0, W, H);
  const t = theme();

  /* faceplate */
  const face = c.createLinearGradient(0, 0, 0, H);
  face.addColorStop(0, '#f8e6bb'); face.addColorStop(.55, '#efd8a6'); face.addColorStop(1, '#e0c287');
  const pad = 5;
  c.fillStyle = face;
  c.beginPath(); c.roundRect(pad, pad, W - pad * 2, H - pad * 2, 7); c.fill();
  c.strokeStyle = '#00000026'; c.lineWidth = 1; c.stroke();

  const cx = W / 2, cy = H - 15, R = Math.max(30, Math.min(W * 0.46, H * 0.76));
  const ang = f => -VU_SWEEP + 2 * VU_SWEEP * f;
  const P0 = (a, r) => [cx + Math.sin(a) * r, cy - Math.cos(a) * r];

  /* arc track */
  c.strokeStyle = '#3a2a1440'; c.lineWidth = 1;
  c.beginPath(); c.arc(cx, cy, R, ang(0) - Math.PI / 2, ang(1) - Math.PI / 2); c.stroke();

  /* red zone 0 → +3 */
  c.strokeStyle = '#b01e10'; c.lineWidth = 3.5; c.lineCap = 'butt';
  c.beginPath(); c.arc(cx, cy, R, ang(vuFrac(0)) - Math.PI / 2, ang(1) - Math.PI / 2); c.stroke();

  /* ticks + labels */
  const fs = Math.max(5.5, Math.min(9.5, R * 0.085));
  c.textAlign = 'center'; c.textBaseline = 'middle';
  for (const [db, f] of VU_ANCH) {
    const a = ang(f);
    const [x1, y1] = P0(a, R - 1), [x2, y2] = P0(a, R - 9);
    const hot = db > 0;
    c.strokeStyle = hot ? '#b01e10' : '#2b1d0e'; c.lineWidth = hot ? 2 : 1.2;
    c.beginPath(); c.moveTo(x1, y1); c.lineTo(x2, y2); c.stroke();
    const [lx, ly] = P0(a, R + 12);
    c.fillStyle = hot ? '#8f1a0e' : '#241708';
    c.font = `700 ${fs}px Archivo, system-ui, sans-serif`;
    c.fillText((db > 0 ? '+' : '') + db, lx, ly);
  }

  /* peak hold tick */
  if (isFinite(m.peak)) {
    const a = ang(vuFrac(m.peak));
    const [px, py] = P0(a, R - 12), [px2, py2] = P0(a, R - 1);
    c.strokeStyle = '#8f1a0e99'; c.lineWidth = 2;
    c.beginPath(); c.moveTo(px, py); c.lineTo(px2, py2); c.stroke();
  }

  /* needle + pivot */
  const na = ang(vuFrac(m.v));
  const [nx, ny] = P0(na, R + 2);
  c.strokeStyle = '#141008'; c.lineWidth = 2; c.lineCap = 'round';
  c.beginPath(); c.moveTo(cx, cy); c.lineTo(nx, ny); c.stroke();
  c.fillStyle = '#141008';
  c.beginPath(); c.arc(cx, cy, 5.5, 0, 7); c.fill();
  c.fillStyle = '#c9b283';
  c.beginPath(); c.arc(cx, cy, 2, 0, 7); c.fill();

  /* printed face lettering */
  c.textAlign = 'center'; c.textBaseline = 'alphabetic';
  c.fillStyle = '#241708';
  c.font = '800 8.5px Archivo, system-ui, sans-serif';
  c.fillText('MADICIN ONE', cx, pad + 13);
  c.fillStyle = '#24170899';
  c.font = '600 6.5px Archivo, system-ui, sans-serif';
  c.fillText('VU  ·  0 VU = −18 dBFS', cx, pad + 23);
  c.textAlign = 'left';
  c.fillStyle = '#241708';
  c.font = '800 11px Archivo, system-ui, sans-serif';
  c.fillText('VU ' + label, pad + 7, H - pad - 5);
  c.textAlign = 'right';
  c.fillStyle = '#24170866';
  c.font = '600 6.5px Archivo, system-ui, sans-serif';
  c.fillText('dB', W - pad - 7, H - pad - 5);

  /* peak LED */
  const ledOn = m.peak > -0.3;
  c.fillStyle = ledOn ? '#ff3b1a' : '#4a3220';
  c.beginPath(); c.arc(W - 15, 15, 3.6, 0, 7); c.fill();
  if (ledOn) { c.fillStyle = '#ff3b1a33'; c.beginPath(); c.arc(W - 15, 15, 8, 0, 7); c.fill(); }
}

/* ---------------- spectrum + EQ ---------------- */
const EQ_HIT = [
  { k: 'hpf', f: () => S.hpf, fk: 'hpf' },
  { k: 'low', f: () => 120 },
  { k: 'mid', f: () => S.midF, fk: 'midF' },
  { k: 'pres', f: () => 4500 },
  { k: 'air', f: () => 12000 }
];
const FXMIN = 20, FXMAX = 20000, PADX = 12;
const fx = (f, W) => PADX + Math.log(f / FXMIN) / Math.log(FXMAX / FXMIN) * (W - PADX - 8);
const xf = (x, W) => FXMIN * Math.pow(FXMAX / FXMIN, (clamp(x, PADX, W - 8) - PADX) / (W - PADX - 8));
const DB_RANGE = 15;
const dy = (db, H) => H / 2 - db / DB_RANGE * (H / 2 - 12);
let eqF = null, eqHit = [];

function eqCurve(c, W, H, t) {
  if (!N.hpf || !ON.eq) { eqHit = []; return; }
  const n = Math.max(2, Math.floor(W / 2));
  if (!eqF || eqF.length !== n) {
    eqF = new Float32Array(n);
    for (let i = 0; i < n; i++) eqF[i] = xf(PADX + i / (n - 1) * (W - PADX - 8), W);
  }
  const tot = new Float32Array(n), mag = new Float32Array(n), ph = new Float32Array(n);
  for (const b of [N.hpf, N.lo, N.md, N.pr, N.ai, N.ds]) {
    b.getFrequencyResponse(eqF, mag, ph);
    for (let i = 0; i < n; i++) tot[i] += 20 * Math.log10(mag[i] || 1e-6);
  }
  /* curve */
  c.strokeStyle = t.ink; c.globalAlpha = .92; c.lineWidth = 2;
  c.beginPath();
  for (let i = 0; i < n; i++) {
    const x = PADX + i / (n - 1) * (W - PADX - 8), y = dy(clamp(tot[i], -DB_RANGE, DB_RANGE), H);
    i ? c.lineTo(x, y) : c.moveTo(x, y);
  }
  c.stroke(); c.globalAlpha = 1;

  /* handles sit ON the response, not at the raw knob value */
  eqHit = EQ_HIT.map(h => {
    const f = h.f(), x = fx(f, W), i = clamp(Math.round((x - PADX) / (W - PADX - 8) * (n - 1)), 0, n - 1);
    const y = dy(clamp(tot[i], -DB_RANGE, DB_RANGE), H);
    c.beginPath(); c.arc(x, y, 7, 0, 7);
    c.fillStyle = t.screen; c.fill();
    c.lineWidth = 2; c.strokeStyle = t.wave; c.stroke();
    c.beginPath(); c.arc(x, y, 2, 0, 7); c.fillStyle = t.wave; c.fill();
    return { h, x, y };
  });
}

function drawSpec() {
  const cv = $('#spec'); if (!cv) return;
  const W = cv.clientWidth, H = cv.clientHeight, d = devicePixelRatio || 1;
  if (!W || !H) return;
  if (cv.width !== Math.round(W * d)) { cv.width = Math.round(W * d); cv.height = Math.round(H * d); }
  const c = cv.getContext('2d');
  c.setTransform(d, 0, 0, d, 0, 0);
  c.clearRect(0, 0, W, H);
  const t = theme();

  /* dB grid */
  c.font = '500 8.5px ui-monospace, Menlo, monospace';
  c.textBaseline = 'middle';
  for (const db of [12, 6, 0, -6, -12]) {
    const y = dy(db, H);
    c.strokeStyle = db === 0 ? t.ink + '2e' : t.ink + '14';
    c.lineWidth = db === 0 ? 1.2 : 1;
    c.beginPath(); c.moveTo(0, y); c.lineTo(W, y); c.stroke();
    c.fillStyle = t.dim; c.textAlign = 'left';
    if (W > 300) c.fillText((db > 0 ? '+' : '') + db, 3, y - 5);
  }
  /* frequency grid */
  c.textAlign = 'right'; c.fillStyle = t.dim;
  for (const f of [100, 1000, 10000]) {
    const x = fx(f, W);
    c.strokeStyle = t.ink + '1a'; c.lineWidth = 1;
    c.beginPath(); c.moveTo(x, 0); c.lineTo(x, H); c.stroke();
    if (W > 260) c.fillText(f >= 1000 ? f / 1000 + 'k' : f, x - 3, H - 7);
  }

  if (!N.spec) return;
  N.spec.getFloatFrequencyData(fd);
  const sr = ctx.sampleRate, bins = fd.length;
  const floorDb = -84;
  c.beginPath();
  for (let x = PADX; x <= W - 8; x++) {
    const f = xf(x, W);
    const i = clamp(Math.round(f / (sr / 2) * bins), 0, bins - 1);
    const db = fd[i] + 4.5 * Math.log2(f / 1000);
    const y = H - clamp((db - floorDb) / (0 - floorDb), 0, 1) * (H - 4);
    x ? c.lineTo(x, y) : c.moveTo(x, y);
  }
  c.lineTo(W - 8, H); c.lineTo(PADX, H); c.closePath();
  const grd = c.createLinearGradient(0, 0, 0, H);
  grd.addColorStop(0, t.acc + '55');
  grd.addColorStop(1, t.acc + '05');
  c.fillStyle = grd; c.fill();

  eqCurve(c, W, H, t);
}

/* spectrum interaction */
(function specInput() {
  const cv = $('#spec'); if (!cv) return;
  let drag = null;
  const pos = e => { const r = cv.getBoundingClientRect(); return { x: e.clientX - r.left, y: e.clientY - r.top, W: r.width, H: r.height }; };
  cv.addEventListener('pointerdown', e => {
    const p = pos(e);
    let best = null, bd = 26;
    for (const h of eqHit) {
      const dd = Math.hypot(h.x - p.x, h.y - p.y);
      if (dd < bd) { bd = dd; best = h; }
    }
    if (best) { drag = best.h; cv.setPointerCapture(e.pointerId); e.preventDefault(); }
  });
  cv.addEventListener('pointermove', e => {
    if (!drag) return;
    const p = pos(e);
    if (drag.fk) setK(drag.fk, clamp(xf(p.x, p.W), P[drag.fk][2], P[drag.fk][3]));
    if (drag.k !== 'hpf') setK(drag.k, clamp((p.H / 2 - p.y) / (p.H / 2 - 12) * DB_RANGE, -12, 12));
  });
  const end = () => { drag = null; };
  cv.addEventListener('pointerup', end);
  cv.addEventListener('pointercancel', end);
  cv.title = 'Drag a dot: sideways changes frequency (HPF, Mid), vertically changes gain.';
})();

/* ---------------- waveform ---------------- */
function computePeaks(b) {
  const n = 2048, out = new Float32Array(n), len = b.length, step = len / n;
  const ch0 = b.getChannelData(0);
  const ch1 = b.numberOfChannels > 1 ? b.getChannelData(1) : ch0;
  for (let i = 0; i < n; i++) {
    const s = Math.floor(i * step), e = Math.min(len, Math.floor((i + 1) * step));
    let mx = 0;
    for (let j = s; j < e; j += 6) {
      const v = Math.max(Math.abs(ch0[j]), Math.abs(ch1[j]));
      if (v > mx) mx = v;
    }
    out[i] = mx;
  }
  return out;
}
const WBUF = 240, wG = new Float32Array(WBUF);
let wP = 0;

function position() {
  if (!buf) return 0;
  const dur = buf.duration;
  if (!playing) return playOffset % dur;
  return (playOffset + (ctx.currentTime - playStart)) % dur;
}
function drawWave() {
  const cv = $('#wave'); if (!cv) return;
  const W = cv.clientWidth, H = cv.clientHeight, d = devicePixelRatio || 1;
  if (!W || !H) return;
  if (cv.width !== Math.round(W * d)) { cv.width = Math.round(W * d); cv.height = Math.round(H * d); }
  const c = cv.getContext('2d');
  c.setTransform(d, 0, 0, d, 0, 0);
  c.clearRect(0, 0, W, H);
  const t = theme();
  const grH = 10, mid = (H - grH) / 2, amp = (H - grH) / 2 - 4;

  /* grid */
  c.strokeStyle = t.ink + '10'; c.lineWidth = 1;
  c.beginPath(); c.moveTo(0, mid); c.lineTo(W, mid); c.stroke();

  if (buf && peaks) {
    const dur = buf.duration, pos = position(), frac = dur ? pos / dur : 0;
    const cut = Math.round(frac * W);
    /* unplayed */
    c.fillStyle = t.dim + '99';
    for (let x = 0; x < W; x++) {
      const idx = Math.floor(x / W * peaks.length);
      const v = Math.min(1, peaks[idx]) * amp;
      if (v > .4) c.fillRect(x, mid - v, 1, v * 2);
    }
    /* played */
    c.fillStyle = t.wave + 'd9';
    for (let x = 0; x < cut; x++) {
      const idx = Math.floor(x / W * peaks.length);
      const v = Math.min(1, peaks[idx]) * amp;
      if (v > .4) c.fillRect(x, mid - v, 1, v * 2);
    }
    /* playhead */
    c.fillStyle = '#ffffffcc'; c.fillRect(cut, 0, 1.5, H - grH);
    c.beginPath(); c.moveTo(cut - 4, 0); c.lineTo(cut + 5, 0); c.lineTo(cut + .5, 6); c.closePath(); c.fill();
  } else {
    c.strokeStyle = t.ink + '18'; c.setLineDash([4, 5]);
    c.beginPath(); c.moveTo(0, mid); c.lineTo(W, mid); c.stroke();
    c.setLineDash([]);
  }

  /* gain reduction ribbon */
  c.fillStyle = t.ink + '0f'; c.fillRect(0, H - grH, W, grH);
  c.fillStyle = t.bad + 'cc';
  for (let x = 0; x < W; x++) {
    const g = wG[(wP + Math.floor(x / W * WBUF)) % WBUF];
    if (g > .2) c.fillRect(x, H - Math.min(grH, g), 1, Math.min(grH, g));
  }
}

/* ---------------- module meters ---------------- */
const GR_NODES = { fet: ['fc'], opto: ['oc'], master: ['gc', 'lim'] };
function rmsPeak(a) {
  a.getFloatTimeDomainData(mbuf);
  let q = 0, pk = 0;
  for (let i = 0; i < mbuf.length; i++) { const x = mbuf[i]; q += x * x; const ax = Math.abs(x); if (ax > pk) pk = ax; }
  return [lin2db(Math.sqrt(q / mbuf.length)), lin2db(pk)];
}
function setBar(el, db) {
  if (!el) return;
  const w = isFinite(db) ? clamp((db + 60) / 60 * 100, 0, 100) : 0;
  el.style.setProperty('--w', w + '%');
}
function modMeters() {
  if (!N.mm) return;
  for (const s in N.mm) {
    const box = document.querySelector(`[data-mm="${s}"]`); if (!box) continue;
    const [, pin] = rmsPeak(N.mm[s].i), [, pout] = rmsPeak(N.mm[s].o);
    const lin = Math.pow(10, clamp(pout, -60, 0) / 20);
    if (vizHist[s]) {
      vizHist[s][vizPos[s]] = lin;
      vizPos[s] = (vizPos[s] + 1) % VIZN;
    }
    setBar(box.querySelector('[data-v=in]'), pin);
    setBar(box.querySelector('[data-v=out]'), pout);
    box.querySelector('[data-t=in]').textContent = isFinite(pin) ? pin.toFixed(1) : '–inf';
    box.querySelector('[data-t=out]').textContent = isFinite(pout) ? pout.toFixed(1) : '–inf';
    if (GR_NODES[s]) {
      const red = GR_NODES[s].reduce((a, k) => a - (N[k].reduction || 0), 0);
      const cell = box.querySelector('[data-v=gr]');
      if (cell) cell.style.setProperty('--w', clamp(red / 20 * 100, 0, 100) + '%');
      const txt = box.querySelector('[data-t=gr]');
      if (txt) txt.textContent = red.toFixed(1);
    }
  }
  const [, mout] = rmsPeak(N.mm.master.o);
  if (isFinite(mout)) outRms += (mout - outRms) * 0.05;
}

/* ---------------- module scopes ---------------- */
const VIZN = 192, vizHist = {}, vizPos = {};
SECTIONS.forEach(([id]) => { vizHist[id] = new Float32Array(VIZN); vizPos[id] = 0; });

function drawViz(id) {
  const cv = document.querySelector(`[data-viz="${id}"]`);
  if (!cv) return;
  const W = cv.clientWidth, H = cv.clientHeight, d = devicePixelRatio || 1;
  if (!W || !H) return;
  if (cv.width !== Math.round(W * d)) { cv.width = Math.round(W * d); cv.height = Math.round(H * d); }
  const c = cv.getContext('2d');
  c.setTransform(d, 0, 0, d, 0, 0);
  c.clearRect(0, 0, W, H);
  const t = theme();
  const mid = H / 2, amp = H / 2 - 4;

  if (id === 'sat' && N.sh && N.sh.curve) {
    /* transfer curve: what the shaper is actually doing to the signal */
    const cur = N.sh.curve;
    c.strokeStyle = t.ink + '22'; c.lineWidth = 1;
    c.beginPath(); c.moveTo(0, H - 4); c.lineTo(W, 4); c.stroke();
    c.strokeStyle = t.acc; c.lineWidth = 2;
    c.beginPath();
    for (let x = 0; x <= W; x++) {
      const inp = x / W * 2 - 1;
      const i = Math.round((inp + 1) / 2 * (cur.length - 1));
      const out = clamp(cur[i] || 0, -1, 1);
      const y = mid - out * amp;
      x ? c.lineTo(x, y) : c.moveTo(x, y);
    }
    c.stroke();
    c.strokeStyle = t.ink + '1f'; c.lineWidth = 1;
    c.beginPath(); c.moveTo(0, mid); c.lineTo(W, mid); c.stroke();
    return;
  }

  const buf = vizHist[id], pos = vizPos[id];
  c.strokeStyle = t.ink + '18'; c.lineWidth = 1;
  c.beginPath(); c.moveTo(0, mid); c.lineTo(W, mid); c.stroke();
  c.fillStyle = t.wave + 'b8';
  for (let x = 0; x < W; x++) {
    const v = buf[(pos + Math.floor(x / W * VIZN)) % VIZN];
    const h = Math.max(0.5, Math.min(1, v) * amp);
    c.fillRect(x, mid - h, 1, h * 2);
  }
  c.fillStyle = t.ink + '22';
  c.fillRect(0, mid, W, 1);
}

/* ---------------- meter loop ---------------- */
function meter() {
  requestAnimationFrame(meter);
  if (!N.aL) return;
  if (!td) {
    td = new Float32Array(2048); tdR = new Float32Array(2048);
    kd = new Float32Array(32768); kdR = new Float32Array(32768);
    fd = new Float32Array(N.spec.frequencyBinCount);
    mbuf = new Float32Array(1024);
  }
  N.aL.getFloatTimeDomainData(td);
  N.aR.getFloatTimeDomainData(tdR);
  let pl = 0, pr = 0, sl = 0, sr = 0, xy = 0;
  for (let i = 0; i < td.length; i++) {
    const a = td[i], b = tdR[i];
    const aa = Math.abs(a), ab = Math.abs(b);
    if (aa > pl) pl = aa;
    if (ab > pr) pr = ab;
    sl += a * a; sr += b * b; xy += a * b;
  }
  const rl = Math.sqrt(sl / td.length), rr = Math.sqrt(sr / td.length);

  for (const [m, r, p] of [[vu.L, rl, pl], [vu.R, rr, pr]]) {
    const db = lin2db(r);
    m.v += ((isFinite(db) ? db + 18 : -60) - m.v) * 0.14;
    const pdb = lin2db(p);
    if (pdb > m.peak || performance.now() > m.hold) { m.peak = pdb; m.hold = performance.now() + 1600; }
  }

  const fmtDb = v => (isFinite(v) ? v.toFixed(1) : '–inf');
  $('#pkL').textContent = fmtDb(lin2db(pl));
  $('#pkR').textContent = fmtDb(lin2db(pr));
  $('#rms').textContent = fmtDb(lin2db((rl + rr) / 2));
  $('#corr').textContent = (sl && sr ? xy / Math.sqrt(sl * sr) : 0).toFixed(2);

  N.kL.getFloatTimeDomainData(kd);
  N.kR.getFloatTimeDomainData(kdR);
  const n = Math.min(kd.length, Math.round(ctx.sampleRate * 0.4));
  let ms = 0;
  for (let i = kd.length - n; i < kd.length; i++) ms += kd[i] * kd[i] + kdR[i] * kdR[i];
  ms /= n;
  const L = -0.691 + 10 * Math.log10(ms);
  $('#lufs').textContent = isFinite(L) && L > -70 ? L.toFixed(1) : '–inf';

  const red = k => isFinite(N[k].reduction) ? N[k].reduction : 0;
  $('#gr_fc').textContent = Math.abs(red('fc')).toFixed(1);
  $('#gr_oc').textContent = Math.abs(red('oc')).toFixed(1);
  $('#gr_gc').textContent = Math.abs(red('gc')).toFixed(1);
  $('#gr_lim').textContent = Math.abs(red('lim')).toFixed(1);

  /* waveform history ring */
  if (N.wOut && playing) {
    const [, amp] = rmsPeak(N.wOut);
    wG[wP] = clamp(-['fc', 'oc', 'gc', 'lim'].reduce((a, k) => a - (N[k].reduction || 0), 0), 0, 10);
    wP = (wP + 1) % WBUF;
  }

  const wt = $('#waveTime');
  if (wt) wt.textContent = fmtTime(position()) + ' / ' + fmtTime(buf ? buf.duration : 0);

  drawVU($('#vuL'), vu.L, 'L');
  drawVU($('#vuR'), vu.R, 'R');
  drawSpec();
  modMeters();
  for (const [id] of SECTIONS) drawViz(id);
  drawWave();
}

/* ---------------- transport ---------------- */
async function ensure() {
  if (!ctx) build();
  if (ctx.state !== 'running') { try { await ctx.resume(); } catch (e) { } }
}
function stopSource() {
  if (src) { try { src.stop(); } catch (e) { } try { src.disconnect(); } catch (e) { } src = null; }
}
function updatePlay() {
  const b = $('#play');
  b.textContent = playing ? 'Stop' : 'Play';
  b.setAttribute('aria-pressed', String(playing));
}
function start() {
  if (!buf) return;
  stopSource();
  src = ctx.createBufferSource();
  src.buffer = buf;
  src.loop = true;
  src.connect(N.src);
  const off = clamp(playOffset % buf.duration, 0, Math.max(0, buf.duration - 0.02));
  src.start(0, off);
  playStart = ctx.currentTime;
  playing = true;
  updatePlay();
}
function stop() {
  if (!buf) { playing = false; updatePlay(); return; }
  playOffset = position();
  stopSource();
  playing = false;
  updatePlay();
}
async function togglePlay() {
  await ensure();
  if (!buf) { status('Load a track first.', 'warn'); $('#loadBtn').focus(); return; }
  playing ? stop() : start();
}
function seekFrac(f) {
  if (!buf) return;
  playOffset = clamp(f, 0, 1) * buf.duration;
  if (playing) start();
}
function setTrack(b, name) {
  buf = b;
  peaks = computePeaks(b);
  curName = name;
  $('#empty').hidden = true;
  $('#waveLabel').textContent = 'Waveform · click to seek';
  playOffset = 0;
  renderSrc();
}
async function loadFile(file, asRef) {
  if (!file) return;
  if (!/^audio\//.test(file.type) && !/\.(wav|aif|aiff|mp3|m4a|aac|ogg|flac)$/i.test(file.name)) {
    status('That is not an audio file — try WAV, AIFF, MP3 or M4A.', 'bad');
    return;
  }
  await ensure();
  status('Decoding ' + file.name + '…', 'warn');
  try {
    const data = await file.arrayBuffer();
    const decoded = await ctx.decodeAudioData(data);
    if (asRef) {
      refs.push({ name: file.name, buf: decoded, prof: profile(decoded) });
      renderSrc();
      status(refs.length + ' reference' + (refs.length > 1 ? 's' : '') + ' loaded. A/B them, or press Match.', 'ok');
    } else {
      setTrack(decoded, file.name);
      status(file.name + ' loaded · ' + fmtTime(decoded.duration), 'ok');
      start();
    }
  } catch (e) {
    status("Couldn't read " + file.name + ' — try WAV, AIFF or MP3.', 'bad');
  }
}
$('#play').addEventListener('click', togglePlay);
$('#loadBtn').addEventListener('click', () => $('#fileIn').click());
$('#refBtn').addEventListener('click', () => $('#refIn').click());
$('#fileIn').addEventListener('change', e => { const f = e.target.files[0]; e.target.value = ''; loadFile(f, false); });
$('#refIn').addEventListener('change', e => { const fs = [...e.target.files]; e.target.value = ''; fs.forEach(f => loadFile(f, true)); });
$('#ab').addEventListener('click', () => {
  bypassAll = !bypassAll;
  $('#ab').setAttribute('aria-pressed', String(bypassAll));
  $('#ab').textContent = bypassAll ? 'B: dry' : 'A/B bypass';
  applyAll();
  status(bypassAll ? 'Hearing the dry signal, strip bypassed.' : 'Back on the strip.', 'ok');
});
$('#preset').addEventListener('change', e => loadPreset(e.target.value));

/* waveform seek */
(function waveSeek() {
  const cv = $('#wave'); if (!cv) return;
  let dragging = false;
  const fracAt = e => {
    const r = cv.getBoundingClientRect();
    return clamp((e.clientX - r.left) / r.width, 0, 1);
  };
  cv.addEventListener('pointerdown', e => {
    if (!buf) { $('#loadBtn').focus(); return; }
    dragging = true; cv.setPointerCapture(e.pointerId);
    seekFrac(fracAt(e)); e.preventDefault();
  });
  cv.addEventListener('pointermove', e => { if (dragging) seekFrac(fracAt(e)); });
  const end = () => { dragging = false; };
  cv.addEventListener('pointerup', end);
  cv.addEventListener('pointercancel', end);
  cv.addEventListener('keydown', e => {
    if (!buf) return;
    if (e.key === 'ArrowRight') { e.preventDefault(); seekFrac(position() / buf.duration + 0.02); }
    if (e.key === 'ArrowLeft') { e.preventDefault(); seekFrac(position() / buf.duration - 0.02); }
  });
})();

/* drag and drop */
(function dnd() {
  const drop = $('#drop');
  let depth = 0;
  const hasFiles = e => e.dataTransfer && [...e.dataTransfer.types].includes('Files');
  window.addEventListener('dragenter', e => { if (!hasFiles(e)) return; depth++; drop.hidden = false; });
  window.addEventListener('dragover', e => {
    if (!hasFiles(e)) return;
    e.preventDefault();
    e.dataTransfer.dropEffect = 'copy';
  });
  window.addEventListener('dragleave', e => { if (!hasFiles(e)) return; depth--; if (depth <= 0) drop.hidden = true; });
  window.addEventListener('drop', e => {
    if (!hasFiles(e)) return;
    e.preventDefault();
    depth = 0; drop.hidden = true;
    const files = [...e.dataTransfer.files];
    if (!files.length) return;
    loadFile(files[0], false);
    files.slice(1).forEach(f => loadFile(f, true));
  });
})();

/* space bar */
window.addEventListener('keydown', e => {
  const tag = (document.activeElement && document.activeElement.tagName) || '';
  if (/^(INPUT|TEXTAREA|SELECT)$/.test(tag)) return;
  if (e.code === 'Space') { e.preventDefault(); togglePlay(); }
});

/* ---------------- sources, references, match ---------------- */
const esc = t => String(t).replace(/[&<>"]/g, c => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;' }[c]));
const refs = [];
let refOn = -1, refSrc = null, trackSpec = null, outRms = -30, curName = '';

function renderSrc() {
  const rows = [];
  rows.push(`<div class="srow">
      <span class="nm${curName ? '' : ' empty-row'}">${curName ? esc(curName) : 'No vocal loaded yet'}</span>
      <em>${buf ? fmtTime(buf.duration) : ''}</em><span></span><span></span></div>`);
  refs.forEach((r, i) => {
    rows.push(`<div class="srow">
      <span class="nm">Ref ${i + 1}: ${esc(r.name)}</span>
      <em>${r.prof.rms.toFixed(1)} dB RMS</em>
      <button type="button" data-ab="${i}" aria-pressed="${refOn === i}">${refOn === i ? 'Back to strip' : 'A/B'}</button>
      <button type="button" data-match="${i}">Match</button></div>`);
  });
  $('#srcList').innerHTML = rows.join('');
  $$('[data-ab]').forEach(b => b.addEventListener('click', () => abRef(+b.dataset.ab)));
  $$('[data-match]').forEach(b => b.addEventListener('click', () => matchTo(refs[+b.dataset.match])));
}

async function abRef(i) {
  await ensure();
  if (refSrc) { try { refSrc.stop(); } catch (e) { } try { refSrc.disconnect(); } catch (e) { } refSrc = null; }
  if (refOn === i) {
    refOn = -1; setT(N.refG.gain, 0); setT(N.mainG.gain, 1);
    status('Back on the strip.', 'ok'); renderSrc(); return;
  }
  refOn = i;
  const r = refs[i];
  refSrc = ctx.createBufferSource(); refSrc.buffer = r.buf; refSrc.loop = true;
  refSrc.connect(N.refG); refSrc.start();
  setT(N.refG.gain, db2(clamp(outRms - r.prof.rms, -24, 24)));
  setT(N.mainG.gain, 0);
  status('Hearing ' + r.name + ', level-matched to the strip. Press again to come back.', 'ok');
  renderSrc();
}

function fft(re, im) {
  const n = re.length;
  for (let i = 1, j = 0; i < n; i++) {
    let b = n >> 1;
    for (; j & b; b >>= 1) j ^= b;
    j ^= b;
    if (i < j) { [re[i], re[j]] = [re[j], re[i]];[im[i], im[j]] = [im[j], im[i]]; }
  }
  for (let len = 2; len <= n; len <<= 1) {
    const a = -2 * Math.PI / len, wr = Math.cos(a), wi = Math.sin(a);
    for (let i = 0; i < n; i += len) {
      let cr = 1, ci = 0;
      for (let j = 0; j < len / 2; j++) {
        const ur = re[i + j], ui = im[i + j];
        const vr = re[i + j + len / 2] * cr - im[i + j + len / 2] * ci;
        const vi = re[i + j + len / 2] * ci + im[i + j + len / 2] * cr;
        re[i + j] = ur + vr; im[i + j] = ui + vi;
        re[i + j + len / 2] = ur - vr; im[i + j + len / 2] = ui - vi;
        const t = cr * wr - ci * wi; ci = cr * wi + ci * wr; cr = t;
      }
    }
  }
}
const BANDS = [[20, 200], [200, 800], [800, 3000], [3000, 8000], [8000, 18000]];
function profile(b) {
  const N2 = 4096, d = b.getChannelData(0);
  const d2 = b.numberOfChannels > 1 ? b.getChannelData(1) : d;
  const sr = b.sampleRate, e = BANDS.map(() => 0);
  const hops = Math.min(240, Math.floor(d.length / N2));
  let tot = 0, sq = 0;
  for (let h = 0; h < hops; h++) {
    const off = Math.floor(h * (d.length - N2) / Math.max(1, hops - 1));
    const re = new Float64Array(N2), im = new Float64Array(N2);
    for (let i = 0; i < N2; i++) {
      const s = (d[off + i] + d2[off + i]) / 2;
      sq += s * s;
      re[i] = s * (0.5 - 0.5 * Math.cos(2 * Math.PI * i / N2));
    }
    tot += N2; fft(re, im);
    for (let k = 1; k < N2 / 2; k++) {
      const f = k * sr / N2, m = re[k] * re[k] + im[k] * im[k];
      BANDS.forEach(([a, z], j) => { if (f >= a && f < z) e[j] += m; });
    }
  }
  const all = e.reduce((x, y) => x + y, 0) || 1;
  return { bands: e.map(x => 10 * Math.log10(x / all + 1e-12)), rms: lin2db(Math.sqrt(sq / tot)) };
}
function matchTo(ref) {
  const base = buf ? (trackSpec || (trackSpec = profile(buf))) : { bands: [-6, -7, -9, -14, -22], rms: -20 };
  const dlt = ref.prof.bands.map((v, i) => clamp(v - base.bands[i], -9, 9));
  const name = 'Custom — ' + ref.name.replace(/\.[^.]+$/, '');
  const p = {
    low: +dlt[0].toFixed(1), mid: +dlt[1].toFixed(1), midF: 450,
    pres: +((dlt[2] + dlt[3]) / 2).toFixed(1), air: +dlt[4].toFixed(1),
    limDrive: +clamp(ref.prof.rms - base.rms, 0, 14).toFixed(1),
    glueThr: Math.round(clamp(ref.prof.rms + 8, -30, -4)), width: 110
  };
  custom[name] = p;
  LS.set('madicin.custom', custom);
  fillPresets(name);
  loadPreset(name, true);
  status(`Built “${name}” — EQ matched across five bands, level matched to ${ref.prof.rms.toFixed(1)} dBFS RMS. Saved as a preset.`, 'ok');
}

/* ---------------- print (24-bit capture) ---------------- */
let rec = null;
function wav(chunks, sr) {
  const len = chunks.reduce((a, c) => a + c[0].length, 0), bytes = 44 + len * 6;
  const b = new DataView(new ArrayBuffer(bytes));
  const w = (o, s) => { for (let i = 0; i < s.length; i++) b.setUint8(o + i, s.charCodeAt(i)); };
  w(0, 'RIFF'); b.setUint32(4, bytes - 8, true); w(8, 'WAVEfmt ');
  b.setUint32(16, 16, true); b.setUint16(20, 1, true); b.setUint16(22, 2, true);
  b.setUint32(24, sr, true); b.setUint32(28, sr * 6, true); b.setUint16(32, 6, true); b.setUint16(34, 24, true);
  w(36, 'data'); b.setUint32(40, len * 6, true);
  let o = 44;
  for (const [l, r] of chunks) {
    for (let i = 0; i < l.length; i++) {
      for (const s of [l[i], r[i]]) {
        const v = Math.max(-1, Math.min(1, s)) * 8388607 | 0;
        b.setUint8(o, v & 255); b.setUint8(o + 1, (v >> 8) & 255); b.setUint8(o + 2, (v >> 16) & 255); o += 3;
      }
    }
  }
  return new Uint8Array(b.buffer);
}
let dl = { save: async ({ filename, data }) => {
  const u = URL.createObjectURL(data), a = document.createElement('a');
  a.href = u; a.download = filename; document.body.appendChild(a); a.click(); a.remove();
  setTimeout(() => URL.revokeObjectURL(u), 5000);
} };
function setPrintUi(on) {
  const b = $('#print');
  b.textContent = on ? 'Stop and save' : 'Print WAV';
  b.setAttribute('aria-pressed', String(on));
}
async function finishPrint() {
  clearTimeout(printTimer);
  const chunks = rec; rec = null;
  setPrintUi(false);
  if (!chunks || !chunks.length) { status('Nothing was captured.', 'bad'); return; }
  const data = wav(chunks, ctx.sampleRate);
  const fn = (curName || 'track').replace(/\.[^.]+$/, '') + ' — MADICIN ONE.wav';
  try {
    await dl.save({ filename: fn, data: new Blob([data], { type: 'audio/wav' }) });
    status('Saved ' + fn + ' · 24-bit · ' + fmtTime(buf ? buf.duration : 0), 'ok');
  } catch (e) {
    status('The download was cancelled.', 'warn');
  }
}
$('#print').addEventListener('click', async () => {
  await ensure();
  if (!buf) { status('Load a track first.', 'warn'); return; }
  if (!rec) {
    rec = [];
    if (playing) stop();
    playOffset = 0;
    start();
    setPrintUi(true);
    status('Recording the strip in real time — ' + fmtTime(buf.duration) + '. It stops by itself at the end.', 'warn');
    printTimer = setTimeout(finishPrint, buf.duration * 1000 + 500);
  } else {
    finishPrint();
  }
});

/* ---------------- session notes ---------------- */
let lay = 'logic';
const f1 = x => (+x).toFixed(1);
function renderLay() {
  const s = S, on = ON, L = [];
  if (lay === 'logic') {
    L.push(`LOGIC PRO — stock-plugin channel strip (save as a Channel Strip Setting: “MADICIN ONE · ${curPreset}”)`, '');
    on.eq && L.push(`1. Channel EQ    HPF ${Math.round(s.hpf)} Hz 12 dB/oct · Low shelf 120 Hz ${f1(s.low)} dB · Bell ${Math.round(s.midF)} Hz ${f1(s.mid)} dB Q 0.9 · Bell 4.5 kHz ${f1(s.pres)} dB · High shelf 12 kHz ${f1(s.air)} dB`);
    on.eq && s.deess > 0 && L.push(`2. DeEsser 2     Frequency 7 kHz · Reduction ${f1(s.deess)} dB`);
    on.fet && L.push(`3. Compressor    Model: Vintage FET · Threshold ${f1(s.fetThr)} dB · Ratio ${f1(s.fetRatio)}:1 · Attack ${f1(s.fetAtk)} ms · Release ${Math.round(s.fetRel)} ms · Make-up ${f1(s.fetGain)} dB · Mix ${Math.round(s.fetMix)}%`);
    on.opto && L.push(`4. Compressor    Model: Vintage Opto · Threshold ${f1(s.optoThr)} dB · Ratio 3:1 · Make-up ${f1(s.optoGain)} dB`);
    on.sat && L.push(`5. ChromaGlow    Model: ${s.satMode === 'Tape' ? 'Magnetic' : s.satMode === 'Tube' ? 'Warm Tube' : 'Modern Tube'} · Drive ${Math.round(s.satDrive / 36 * 100)}% · Mix ${Math.round(s.satMix)}% · Output ${f1(s.satTrim)} dB`);
    on.space && L.push('', `SENDS  Bus 1 → ChromaVerb  Room: ${s.verbType === 'Plate' ? 'Vocal Plate' : s.verbType === 'Hall' ? 'Concert Hall' : 'Chamber'} · Decay ${f1(s.verbDecay)} s · Pre-delay ${Math.round(s.verbPre)} ms · Damping ${Math.round(s.verbDamp / 1000)} kHz · Send ${Math.round(s.verbMix)}%`,
      s.dlyMix > 0 ? `       Bus 2 → Tape Delay  Time ${Math.round(s.dlyTime)} ms · Feedback ${Math.round(s.dlyFb)}% · Low-pass 6 kHz · Send ${Math.round(s.dlyMix)}%` : '       Bus 2 → Tape Delay  off');
    on.air && L.push('', `AIR             High shelf ${Math.round(s.airTone)} Hz ${f1(s.airGain)} dB · Shimmer ${Math.round(s.shimmer)}% · Mix ${Math.round(s.airMix)}%`);
    on.master && L.push('', 'STEREO OUT / BUS',
      `  Compressor      Model: Classic VCA · Threshold ${f1(s.glueThr)} dB · Ratio ${f1(s.glueRatio)}:1 · Attack 10 ms · Release Auto`,
      `  Channel EQ      Tilt 700 Hz · low shelf ${f1(-s.tilt)} dB / high shelf ${f1(s.tilt)} dB`,
      `  Stereo Spread   Spread ${f1(s.width / 100)}`,
      `  Adaptive Limiter  Gain ${f1(s.limDrive)} dB · Out Ceiling ${f1(s.ceiling)} dB · True Peak on`,
      `  Output          ${f1(s.out)} dB`);
  } else if (lay === 'pt') {
    L.push('PRO TOOLS — insert chain with stock AAX plugins (save as a Track Preset)', '');
    on.eq && L.push(`a. EQ III 7-Band    HPF ${Math.round(s.hpf)} Hz · LF shelf 120 Hz ${f1(s.low)} dB · MF ${Math.round(s.midF)} Hz ${f1(s.mid)} dB · HMF 4.5 kHz ${f1(s.pres)} dB · HF shelf 12 kHz ${f1(s.air)} dB`);
    on.eq && s.deess > 0 && L.push(`b. Dyn3 De-Esser    7 kHz · Range −${f1(s.deess)} dB`);
    on.fet && L.push(`c. BF-76            Input ${f1(-s.fetThr)} dB · Ratio ${s.fetRatio >= 12 ? '12' : s.fetRatio >= 8 ? '8' : '4'} · Attack fast · Release ${s.fetRel < 100 ? 'fast' : 'mid'} · Parallel aux ${Math.round(s.fetMix)}%`);
    on.opto && L.push(`d. Dyn3 Compressor   Threshold ${f1(s.optoThr)} dB · Ratio 3:1 · Attack 10 ms · Release 500 ms · Gain ${f1(s.optoGain)} dB`);
    on.sat && L.push(`e. Lo-Fi / SansAmp   Saturation ${Math.round(s.satDrive / 36 * 100)}% (${s.satMode}) · Mix ${Math.round(s.satMix)}%`);
    on.space && L.push(`   Send A → D-Verb   ${s.verbType} · Decay ${f1(s.verbDecay)} s · Pre ${Math.round(s.verbPre)} ms · HF cut ${Math.round(s.verbDamp / 1000)} kHz`, `   Send B → Mod Delay III · ${Math.round(s.dlyTime)} ms · FB ${Math.round(s.dlyFb)}%`);
    on.air && L.push(`   AIR (aux)      High shelf ${Math.round(s.airTone)} Hz ${f1(s.airGain)} dB · Shimmer ${Math.round(s.shimmer)}%`);
    on.master && L.push(`Master: Dyn3 Compressor ${f1(s.glueThr)} dB ${f1(s.glueRatio)}:1 → EQ III tilt ${f1(s.tilt)} dB → Maxim · Threshold −${f1(s.limDrive)} dB · Ceiling ${f1(s.ceiling)} dB`);
  } else {
    L.push('PRINT & DRAG — the fastest way into any session', '',
      '1. Bounce the dry track from Logic in place (⌃⌘B) and load it here.',
      '2. Pick a preset, or load a reference from your own session and press Match.',
      '3. Press Print WAV. It records the strip in real time and stops at the end.',
      '4. Drag the 24-bit WAV onto a new track under the original.',
      '', 'The exact settings travel with Save preset (.json) and with any Tune request.');
  }
  const el = $('#lay');
  if (el) el.textContent = L.join('\n');
}
$$('[data-lay]').forEach(b => b.addEventListener('click', () => {
  lay = b.dataset.lay;
  $$('[data-lay]').forEach(x => x.setAttribute('aria-pressed', String(x === b)));
  renderLay();
}));
$('#copyLay').addEventListener('click', () => {
  const text = $('#lay').textContent;
  if (navigator.clipboard && navigator.clipboard.writeText) {
    navigator.clipboard.writeText(text).then(() => status('Recipe copied.', 'ok'), () => status('Copy blocked — select the text instead.', 'warn'));
  } else {
    status('Copy blocked — select the text instead.', 'warn');
  }
});
$('#dlPreset').addEventListener('click', async () => {
  const json = JSON.stringify({ name: curPreset, strip: 'MADICIN ONE', version: '2.0.0', on: ON, settings: S }, null, 2);
  try {
    await dl.save({ filename: 'MADICIN ONE preset.json', data: new Blob([json], { type: 'application/json' }) });
    status('Preset saved.', 'ok');
  } catch (e) { status('Save cancelled.', 'warn'); }
});

/* ---------------- Billo OS lane ---------------- */
let rt = 'tune', undo = null;
const SB = 'https://hnzekejoaamsnmtqtwie.supabase.co';
const SBK = 'sb_publishable_51ybFNizblfWMqL_qdekcg_kZT7nXHy';
const ost = {
  get() { try { return JSON.parse(localStorage.getItem('billo.sound.os') || 'null'); } catch (e) { return null; } },
  set(v) { try { localStorage.setItem('billo.sound.os', JSON.stringify(v)); } catch (e) { } },
  del() { try { localStorage.removeItem('billo.sound.os'); } catch (e) { } }
};
async function sb(path, body, tk) {
  const r = await fetch(SB + path, {
    method: 'POST',
    headers: { apikey: SBK, Authorization: 'Bearer ' + (tk || SBK), 'Content-Type': 'application/json' },
    body: JSON.stringify(body || {})
  });
  const j = await r.json().catch(() => null);
  if (!r.ok) throw new Error((j && (j.msg || j.message || j.error_description || j.error)) || 'Error ' + r.status);
  return j;
}
function keep(j) {
  const old = ost.get();
  ost.set({ at: j.access_token, rt: j.refresh_token, exp: Date.now() + (j.expires_in || 3600) * 1000, email: (j.user && j.user.email) || (old && old.email) || '' });
}
async function tok() {
  const a = ost.get(); if (!a) return null;
  if (a.exp - 60000 < Date.now()) {
    try { keep(await sb('/auth/v1/token?grant_type=refresh_token', { refresh_token: a.rt })); }
    catch (e) { ost.del(); return null; }
  }
  return ost.get().at;
}
$('#authF').addEventListener('submit', async e => {
  e.preventDefault();
  reqStatus('Signing in…', 'warn');
  try {
    keep(await sb('/auth/v1/token?grant_type=password', { email: $('#authE').value.trim(), password: $('#authP').value }));
    $('#authP').value = '';
    $('#authF').dataset.open = 'false';
    reqStatus('Connected. Press Tweak the sound.', 'ok');
  } catch (er) { reqStatus(String(er.message || er), 'bad'); }
});
$$('[data-rt]').forEach(b => b.addEventListener('click', () => {
  rt = b.dataset.rt;
  $$('[data-rt]').forEach(x => x.setAttribute('aria-pressed', String(x === b)));
}));
function applyPatch(patch) {
  const moved = [];
  for (const k in patch) {
    const v = patch[k];
    if (P[k] && isFinite(+v)) { S[k] = clamp(+v, P[k][2], P[k][3]); moved.push(k); }
    else if (SEL[k] && SEL[k][1].includes(v)) { S[k] = v; moved.push(k); }
    else if (k in ON && typeof v === 'boolean') { ON[k] = v; moved.push(k); }
  }
  syncUI(); if (ctx) makeIR(); applyAll();
  return moved;
}
$('#undoTweak').addEventListener('click', () => {
  if (!undo) return;
  Object.assign(S, undo.S); Object.assign(ON, undo.ON);
  undo = null; $('#undoTweak').disabled = true;
  syncUI(); if (ctx) makeIR(); applyAll();
  reqStatus('Back to how it was before the tweak.', 'ok');
});
$('#send').addEventListener('click', async () => {
  const text = $('#reqText').value.trim();
  if (!text) { reqStatus('Say what you want changed first.', 'warn'); $('#reqText').focus(); return; }
  const tk = await tok();
  if (!tk) {
    $('#authF').dataset.open = 'true';
    reqStatus('Sign in once with the Billo OS owner account. It stays in this browser.', 'warn');
    return;
  }
  const prompt = 'You are tuning MADICIN ONE, a channel strip on billysorrells.com/billotech (Billo Sound). Request type: ' + rt +
    '. Answer in two or three plain sentences, then end with ONE line of the form  SET: {"param":value,...}  using only these params and ranges: ' +
    JSON.stringify(Object.fromEntries(Object.entries(P).map(([k, v]) => [k, [v[2], v[3], v[5]]]))) +
    ' , satMode in ["Tape","Tube","Transformer"], verbType in ["Plate","Hall","Chamber"], and section switches eq/fet/opto/sat/space/master as true/false. Anything else is ignored.\nCurrent preset: ' + curPreset +
    '\nCurrent settings: ' + JSON.stringify(S) + '\nSections on: ' + JSON.stringify(ON) + '\nTrack: ' + (curName || 'none') + '\nRequest: ' + text;
  reqStatus('Sent to your Billo OS lane…', 'warn');
  try {
    const t = await sb('/rest/v1/rpc/os_task_create', {
      p_title: ('Madicin One: ' + text).replace(/\s+/g, ' ').slice(0, 90),
      p_kind: 'ask', p_instructions: prompt,
      p_input: { lane: 'claude', prompt, from: 'madicin-one', type: rt, preset: curPreset, settings: { ...S }, on: { ...ON }, track: curName || null },
      p_caps: ['claude-sub'], p_priority: 70
    }, tk);
    $('#reqText').value = '';
    for (let i = 0; i < 60; i++) {
      await new Promise(r => setTimeout(r, i < 5 ? 2500 : 5000));
      const b = await sb('/rest/v1/rpc/os_agents_board', {}, await tok());
      const row = (b.tasks || []).find(x => x.id === t.id);
      if (i === 1 && !(b.agents || []).some(a => a.online && a.enabled && !a.kill && (a.caps || []).indexOf('claude-sub') >= 0)) {
        reqStatus('In your Billo OS queue. The Mac runner for the Claude lane is offline; it answers when the Mac is on.', 'warn');
      }
      if (!row || !['done', 'failed', 'dead'].includes(row.status)) continue;
      if (row.status !== 'done') { reqStatus('The lane could not answer: ' + (row.error || row.status) + '.', 'bad'); return; }
      const o = row.output;
      const raw = !o ? '' : typeof o === 'string' ? o : o.text || o.answer || JSON.stringify(o);
      const m = raw.match(/SET:\s*(\{[\s\S]*?\})\s*$/m);
      let moved = [];
      if (m) {
        try { undo = { S: { ...S }, ON: { ...ON } }; moved = applyPatch(JSON.parse(m[1])); $('#undoTweak').disabled = !moved.length; } catch (e) { }
      }
      reqStatus(raw.replace(/SET:[\s\S]*$/m, '').trim() + (moved.length ? ' — moved ' + moved.length + ' control' + (moved.length > 1 ? 's' : '') + '.' : ''), 'ok');
      return;
    }
    reqStatus('Still waiting. The answer will be in Billo OS under Agents when it lands.', 'warn');
  } catch (er) {
    reqStatus('The lane did not take it: ' + (er.message || er) + '.', 'bad');
  }
});

/* ---------------- boot ---------------- */
fillPresets();
buildRack();
let restored = false;
try { restored = restoreState(); } catch (e) { restored = false; }
if (restored) {
  if (curPreset && allPresets()[curPreset]) { $('#preset').value = curPreset; }
  syncUI();
  try { build(); } catch (e) { }
  presetSnapshot = JSON.stringify([S, ON]);
  markDirty();
} else {
  try { build(); } catch (e) { }
  loadPreset(curPreset, true);
}
setSkin(document.body.dataset.skin || 'classic', false);
renderSrc();
renderLay();
requestAnimationFrame(meter);

window.addEventListener('resize', () => { memoTheme = null; });
window.addEventListener('beforeunload', () => { try { saveState(); } catch (e) { } });
}
