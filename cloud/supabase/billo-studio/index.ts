// billo-studio — BilloTech AI Promo Studio backend (BILLO BINDER, one OS).
// Writes every order, music-video request and Houston prospect into public.biz_leads (plan_slug = 'promo-studio').
// Public:  POST /free (instant hooks)  POST /claim (after Square checkout → auto-deliver)
// Public:  POST /order                       (storefront form; rate limited per IP)
// Public:  GET  /config (PayPal, Zelle, reel URL)
// Console: POST /config  GET  /pipeline  GET /warm  POST /lead  PATCH /lead?id=  POST /import   (header x-studio-key)
// Console key is checked against os.app_keys (sha256), never stored in plain text.
import postgres from "npm:postgres@3.4.5";

async function connect() {
  const DIRECT = Deno.env.get("SUPABASE_DB_URL")!;
  const ref = (Deno.env.get("SUPABASE_URL") || "").match(/^https:\/\/([a-z0-9]+)\./)?.[1];
  for (const host of ["aws-0-us-east-1.pooler.supabase.com", "aws-1-us-east-1.pooler.supabase.com"]) {
    if (!ref) break;
    try {
      const u = new URL(DIRECT); u.username = "postgres." + ref; u.hostname = host; u.port = "6543";
      const c = postgres(u.toString(), { max: 3, idle_timeout: 10, max_lifetime: 300, connect_timeout: 4, prepare: false });
      await c`select 1`;
      return c;
    } catch (_) { /* next host */ }
  }
  return postgres(DIRECT, { max: 1, idle_timeout: 10, prepare: false });
}
const sql = await connect();

const PLAN = "promo-studio";
const PKGS: Record<string, { name: string; price: number; kind: string; link?: string; instant?: boolean }> = {
  free: { name: "Free Hook Generator", price: 0, kind: "lead", instant: true },
  hookkit: { name: "Hook Kit", price: 29, kind: "kit", instant: true, link: "https://square.link/u/KNiFQnbM" },
  mvplan: { name: "Music Video Plan", price: 49, kind: "kit", instant: true, link: "https://square.link/u/F6noHjmK" },
  quick: { name: "Quick Reel", price: 99, kind: "order", link: "https://square.link/u/gAvkTV5h" },
  lite: { name: "Monthly Lite", price: 299, kind: "order", link: "https://square.link/u/WKvooUGr" },
  starter: { name: "Starter Reel", price: 250, kind: "order", link: "https://square.link/u/bu38ttpb" },
  show: { name: "Show Promo Kit", price: 400, kind: "order", link: "https://square.link/u/v9OcIoLL" },
  monthly: { name: "Monthly", price: 750, kind: "order", link: "https://square.link/u/g1FxGAF7" },
  event: { name: "Event Launch", price: 1500, kind: "order", link: "https://square.link/u/A0ZXHhNK" },
  visualizer: { name: "Music Visualizer", price: 300, kind: "music-video", link: "https://square.link/u/ZAo2u9N6" },
  lyric: { name: "Lyric Video", price: 350, kind: "music-video", link: "https://square.link/u/jY1WoTB8" },
  mv: { name: "AI Music Video", price: 1200, kind: "music-video", link: "https://square.link/u/d660kIgg" },
};
const STAGES = new Set(["prospect", "claimed", "dm-sent", "replied", "new", "paid", "brief", "rendering", "delivered", "monthly", "lost"]);


// ---------------- instant kit generators (templates, no paid AI) ----------------
const pickN = <T,>(a: T[], n: number, seed: number) => { const o = [...a]; let x = seed || 7; for (let i = o.length - 1; i > 0; i--) { x = (x * 9301 + 49297) % 233280; const j = Math.floor((x / 233280) * (i + 1)); [o[i], o[j]] = [o[j], o[i]]; } return o.slice(0, n); };
const TYPES: Record<string, { thing: string; scene: string; tags: string }> = {
  lounge: { thing: "the vibe", scene: "dim lounge, gold practicals, smoke curling through the light", tags: "#HoustonNightlife #HookahLounge #CigarLounge" },
  restaurant: { thing: "the plate", scene: "steam rising off the signature dish, hands reaching in", tags: "#HoustonEats #HoustonFoodie #HTXfood" },
  barber: { thing: "the cut", scene: "clippers buzzing, the fade getting cleaner every pass, mirror reveal", tags: "#HoustonBarber #FreshCut #HTXbarber" },
  salon: { thing: "the look", scene: "chair spin reveal, glossy hair catching the ring light", tags: "#HoustonHair #HoustonSalon #HTXbeauty" },
  boutique: { thing: "the fit", scene: "outfit change on the beat, racks and mirrors, slow-mo twirl", tags: "#HoustonBoutique #HTXfashion #ShopLocalHouston" },
  realtor: { thing: "the house", scene: "front door swinging open to golden-hour light, slow glide through the living room", tags: "#HoustonRealEstate #HTXhomes #HoustonRealtor" },
  comic: { thing: "the show", scene: "spotlight on an empty mic, crowd roar building, punchline face", tags: "#HoustonComedy #StandUp #ComedyShow" },
  artist: { thing: "the song", scene: "artist under one hard light, skyline behind, bass hitting", tags: "#HoustonArtist #HTXmusic #NewMusic" },
  fitness: { thing: "the workout", scene: "chalk dust, last rep in slow motion, sweat catching the light", tags: "#HoustonFitness #HTXgym #HoustonTrainer" },
  auto: { thing: "the shine", scene: "foam cannon, wipe-down reveal, paint like a mirror", tags: "#HoustonCars #CarDetailing #HTXcars" },
  other: { thing: "the spot", scene: "the best-looking corner of the business, people enjoying it", tags: "#HoustonBusiness #SupportLocalHouston" },
};
const HOOKT = [
  "POV: you're the last person in {city} who doesn't know about {biz}.",
  "{city} has three seasons: hot, hotter and {biz} season.",
  "I asked a comedian to sell {biz}. He said one word: watch.",
  "Nobody: … {biz} on a {day}:",
  "Tell me you're from {city} without telling me — (cut to {thing} at {biz}).",
  "Rating {city} {kind} like a roast. {biz} wins and it's not close.",
  "If {thing} at {biz} was a person, it'd have a restraining order from boring.",
  "The traffic on 610 moved for this. {biz}.",
  "Stop scrolling. Your {day} plans just changed.",
  "Three seconds. That's how long it takes to fall in love with {thing} at {biz}.",
  "Your ex is posting. You could be at {biz}.",
  "{offer} — and I'm not even supposed to tell you that.",
  "We tested {thing} at {biz} so you don't have to. (We'd do it again.)",
  "This is your sign. {biz}. {offer}.",
];
const CAM = ["slow dolly push-in", "orbit around the subject", "handheld follow", "crane-down reveal", "low-angle tracking shot", "static wide, then snap zoom"];
const RIG = "Shot on a large-format cinema camera with an anamorphic lens (oval bokeh, horizontal flares), reframed for 9:16. Full lighting package: motivated warm key, soft fill, hard rim light separating subject from background, practicals glowing in frame, light haze.";
function fillT(t: string, v: Record<string, string>) { return t.replace(/\{(\w+)\}/g, (_, k) => v[k] || ""); }
function hookKit(i: Record<string, string>, full: boolean) {
  const ty = TYPES[i.type] || TYPES.other;
  const v = { biz: i.biz || "your spot", city: i.city || "Houston", thing: ty.thing, kind: (i.type || "spots") + (i.type?.endsWith("s") ? "" : "s"), day: i.day || "Friday night", offer: i.offer || "first-timers get the hookup" };
  const seed = [...(v.biz + v.city)].reduce((a, c) => a + c.charCodeAt(0), 0);
  const hooks = pickN(HOOKT, full ? 10 : 3, seed).map((h) => fillT(h, v));
  const caption = `${hooks[0]}\n\n${v.offer}. 📍${v.city}\nTag who you're bringing.`;
  const tags = `${ty.tags} #Houston #HTX #Htown #SupportLocal`;
  if (!full) return { hooks, caption, tags, upsell: "Get all 10 hooks, two scripts, a shot list and ready-to-paste AI video prompts in the $29 Hook Kit." };
  const cams = pickN(CAM, 5, seed + 3);
  const s15 = `15-SECOND SCRIPT\n0–3s  HOOK (on screen + voice): "${hooks[0]}"\n3–10s SHOW IT: ${ty.scene} — ${v.biz}\n10–13s PROOF: a real customer reaction or the money shot of ${v.thing}\n13–15s CTA: "${v.offer}. ${v.biz}, ${v.city}. Link in bio."`;
  const s30 = `30-SECOND SCRIPT\n0–3s  HOOK: "${hooks[1]}"\n3–8s  SET-UP: who it's for and the problem (boring ${v.day}, mid ${v.thing})\n8–20s SHOW IT: three fast shots — ${ty.scene}; a detail close-up; people enjoying it\n20–26s PAYOFF: the best line from a customer or the owner, one take, real\n26–30s CTA: "${v.offer}. ${v.biz}. Pull up."`;
  const shots = cams.map((c, k) => `${k + 1}. ${c} — ${k === 0 ? "hook frame, subject centered, room for text" : k === 4 ? "hero end frame, logo space, hold 2s" : ty.scene}`).join("\n");
  const prompts = [0, 1].map((k) => `PROMPT ${k + 1} (${k ? 30 : 15}s, Seedance 2.5 / any AI video model — draft at 480–720p, upscale the keeper)\n${RIG}\nScene: ${ty.scene}, at ${v.biz} in ${v.city}.\nAction: ${hooks[k]}\nCamera: ${cams[k]}, deliberate, landing on a clean hero frame.\nOne continuous take; true-to-life skin tones, steady eye-lines, no warped text.\nUpload 3–5 real photos of the place/product as references.`).join("\n\n");
  const plan = ["Day 1: Hook 1 video (15s)", "Day 2: Story — behind the counter / owner intro", "Day 3: Hook 2 video", "Day 4: Customer reaction clip", "Day 5: Offer post (carousel)", "Day 6: Hook 3 video (30s)", "Day 7: Repost best performer as a Story with a poll", "Day 8: Hook 4", "Day 9: Behind the scenes of making the video", "Day 10: Hook 5", "Day 11: Collab post with a regular", "Day 12: Hook 6", "Day 13: Weekend countdown Story", "Day 14: Best hook again with a new first 3 seconds"].join("\n");
  return { hooks, caption, tags, s15, s30, shots, prompts, plan };
}
function mvPlan(i: Record<string, string>) {
  const bpm = Math.min(220, Math.max(50, Number(i.bpm) || 140)), bar = 240 / bpm;
  const [m, s] = String(i.len || "3:00").split(":").map(Number); const len = (m || 0) * 60 + (s || 0) || 180;
  const tmpl: [string, number][] = [["Intro", 8], ["Verse 1", 16], ["Hook", 8], ["Verse 2", 16], ["Hook", 8], ["Bridge", 8], ["Verse 3", 16], ["Hook", 8], ["Outro", 8]];
  const locs = ["Downtown skyline (Eleanor Tinsley Park)", "Third Ward / Emancipation Park", "Buffalo Bayou", "EaDo warehouses", "Montrose murals", "Midtown at night", "Studio — black cyc + practicals"];
  const artist = i.biz || i.artist || "the artist", song = i.song || "the song";
  let t = 0; const out: string[] = []; let take = 0;
  for (const [idx, [name, bars]] of tmpl.entries()) {
    if (t >= len - bar) break;
    const dur = idx === tmpl.length - 1 ? len - t : Math.min(bars * bar, len - t), hook = /Hook/.test(name), loc = locs[(take + (hook ? 0 : 1)) % locs.length];
    for (let st = 0; st < dur - bar / 2; st += 30) {
      take++; const L = Math.min(30, dur - st); const at = t + st;
      out.push(`TAKE ${take} · ${name} · starts ${Math.floor(at / 60)}:${String(Math.round(at % 60)).padStart(2, "0")} · ${Math.round(L)}s · ${loc}\n${RIG}\nMusic video for "${song}" by ${artist} — ${name}. ${bpm} BPM; cut every ${hook ? 1 : 2} bar(s) (${(bar * (hook ? 1 : 2)).toFixed(2)}s).\nLocation: ${loc}, Houston. ${i.what ? "Concept: " + i.what.slice(0, 300) : ""}\nCamera ${hook ? "punches in on the downbeat, whip pans on bar lines" : "moves on measured dolly and steadicam"}. One continuous ${Math.round(L)}s take; real skin tones, no warped text.${hook ? "\nLip sync: film the artist's real performance for this section and use this take for environment + camera." : ""}`);
    }
    t += dur;
  }
  return { bpm, bar: Number(bar.toFixed(3)), takes: take, plan: `MUSIC VIDEO PLAN — ${artist} · "${song}" · ${bpm} BPM\nOne bar = ${bar.toFixed(2)}s. Draft every take at 480–720p, check the motion, then upscale the keepers.\n\n` + out.join("\n\n") + `\n\nEDIT: lay takes on the song's bar grid; cut on every listed cut point; hooks cut every bar. Export a director's cut + 3 vertical teasers.` };
}
async function squareVerify(orderId: string, cents: number) {
  try {
    const [r] = await sql`select decrypted_secret v from vault.decrypted_secrets where name = 'pay_square_access_token'`;
    if (!r?.v || !orderId) return null;
    const res = await fetch("https://connect.squareup.com/v2/orders/" + encodeURIComponent(orderId), { headers: { authorization: "Bearer " + r.v, "square-version": "2025-01-23" }, signal: AbortSignal.timeout(10000) });
    const d = await res.json(); const o = d.order; if (!o) return false;
    const paid = (o.tenders || []).reduce((a: number, t: { amount_money?: { amount?: number } }) => a + (t.amount_money?.amount || 0), 0);
    return (o.state === "COMPLETED" || o.state === "OPEN") && paid >= cents;
  } catch { return null; }
}

const CORS = {
  "Access-Control-Allow-Origin": "*",
  "Access-Control-Allow-Methods": "GET,POST,PATCH,OPTIONS",
  "Access-Control-Allow-Headers": "content-type,x-studio-key",
  "Access-Control-Max-Age": "86400",
};
const j = (b: unknown, status = 200) => new Response(JSON.stringify(b), { status, headers: { ...CORS, "content-type": "application/json" } });
const bad = (s: number, m: string) => j({ error: m }, s);
const clip = (v: unknown, n = 500) => (typeof v === "string" ? v.trim().slice(0, n) : "");
async function sha256(s: string) {
  const d = await crypto.subtle.digest("SHA-256", new TextEncoder().encode(s));
  return [...new Uint8Array(d)].map((b) => b.toString(16).padStart(2, "0")).join("");
}
async function isAdmin(req: Request) {
  const k = (req.headers.get("x-studio-key") || "").trim();
  if (!k) return false;
  const h = await sha256(k);
  const r = await sql`select 1 from os.app_keys where app = ${PLAN} and key_hash = ${h}`;
  return r.length > 0;
}

Deno.serve(async (req) => {
  if (req.method === "OPTIONS") return new Response(null, { headers: CORS });
  const url = new URL(req.url);
  const path = url.pathname.replace(/^.*\/billo-studio/, "") || "/";
  try {
    if (path === "/" || path === "/health") return j({ ok: true, service: "billo-studio", packages: PKGS });
    if (path === "/config" && req.method === "GET") {
      const [r] = await sql`select coalesce(model->'public','{}'::jsonb) pub from public.biz_plans where slug = ${PLAN}`;
      return j({ config: r?.pub || {} });
    }

    // ---------- free hook generator (lead magnet, fully automated) ----------
    if (path === "/free" && req.method === "POST") {
      const b = await req.json().catch(() => ({}));
      if (clip(b.website)) return j({ ok: true });
      const name = clip(b.name, 120), email = clip(b.email, 160), biz = clip(b.biz, 160);
      if (!biz || !/^[^@\s]+@[^@\s]+\.[^@\s]+$/.test(email)) return bad(400, "Business name and a valid email are required.");
      const inputs = { biz, type: clip(b.type, 20), city: clip(b.city, 60) || "Houston", offer: clip(b.offer, 120), day: clip(b.day, 40) };
      const kit = hookKit(inputs, false);
      const ex = await sql`select id from public.biz_leads where plan_slug = ${PLAN} and lower(email) = lower(${email}) and kind = 'lead' limit 1`;
      if (!ex.length) await sql`insert into public.biz_leads (plan_slug, kind, name, email, phone, org, city, detail, est_value, status, source)
        values (${PLAN}, 'lead', ${name || biz}, ${email}, ${clip(b.phone, 40) || null}, ${biz}, ${inputs.city}, ${sql.json({ pkg: "free", ...inputs, paid: 0 })}, 29, 'prospect', 'free-hooks')`;
      return j({ ok: true, kit });
    }

    // ---------- payment claim after Square checkout (automated fulfilment) ----------
    if (path === "/claim" && req.method === "POST") {
      const b = await req.json().catch(() => ({}));
      const code = clip(b.code, 20), pk = clip(b.pkg, 20), p = PKGS[pk];
      if (!code || !p) return bad(400, "Missing order.");
      const [row] = await sql`select id, status, detail, created_at from public.biz_leads where plan_slug = ${PLAN} and detail->>'code' = ${code} and detail->>'pkg' = ${pk} limit 1`;
      if (!row) return bad(404, "Order not found.");
      const d = row.detail || {};
      if (!["new", "claimed", "paid", "delivered"].includes(row.status)) return bad(409, "Order is not open.");
      if (Date.now() - new Date(row.created_at).getTime() > 6 * 3600e3 && !d.claimed_at) return bad(410, "Order expired — place it again.");
      const orderId = clip(b.orderId, 80);
      const verified = await squareVerify(orderId, p.price * 100);
      if (verified === false) return bad(402, "Square hasn't confirmed this payment yet. Refresh in a minute.");
      let kit: unknown = d.kit || null;
      if (!kit && p.instant) kit = pk === "mvplan" ? mvPlan(d) : hookKit(d, true);
      const status = p.instant ? "delivered" : "paid";
      await sql`update public.biz_leads set status = ${status}, detail = detail || ${sql.json({ paid: p.price, claimed_at: d.claimed_at || new Date().toISOString(), square_order_id: orderId || d.square_order_id || null, verified: verified === true, kit, delivered_at: p.instant ? new Date().toISOString() : null })} where id = ${row.id}`;
      return j({ ok: true, status, verified: verified === true, kit, package: p.name });
    }

    // ---------- public order ----------
    if (path === "/order" && req.method === "POST") {
      const b = await req.json().catch(() => ({}));
      if (clip(b.website)) return j({ ok: true, id: "BT-OK" }); // honeypot
      const name = clip(b.name, 120), email = clip(b.email, 160), biz = clip(b.biz, 160);
      if (!name || !/^[^@\s]+@[^@\s]+\.[^@\s]+$/.test(email)) return bad(400, "Name and a valid email are required.");
      const p = PKGS[clip(b.pkg, 20)] || PKGS.starter;
      const ip = await sha256((req.headers.get("x-forwarded-for") || "").split(",")[0] + "|studio");
      const [{ n }] = await sql`select count(*)::int n from public.biz_leads where plan_slug = ${PLAN} and source = 'billotech/studio' and detail->>'ip' = ${ip} and created_at > now() - interval '1 day'`;
      if (n >= 15) return bad(429, "Too many orders from this connection today. Email billysorrells@gmail.com.");
      const code = "BT-" + Date.now().toString(36).toUpperCase().slice(-6);
      const detail = {
        code, ip, pkg: Object.keys(PKGS).find((k) => PKGS[k] === p), pkg_name: p.name,
        due: clip(b.due, 20), what: clip(b.what, 2000), vibe: clip(b.vibe, 60), assets: clip(b.assets, 500),
        song: clip(b.song, 500), artist: clip(b.artist, 160), bpm: clip(b.bpm, 10), len: clip(b.len, 8),
        type: clip(b.type, 20), offer: clip(b.offer, 120), day: clip(b.day, 40), biz, city: clip(b.city, 60) || "Houston", paid: 0,
      };
      await sql`insert into public.biz_leads (plan_slug, kind, name, email, phone, org, city, detail, est_value, status, source)
        values (${PLAN}, ${p.kind}, ${name}, ${email}, ${clip(b.phone, 40) || null}, ${biz || null}, ${clip(b.city, 80) || "Houston"},
        ${sql.json(detail)}, ${p.price}, 'new', 'billotech/studio')`;
      return j({ ok: true, id: code, package: p.name, price: p.price, checkout: p.link || null, instant: !!p.instant });
    }

    // ---------- console ----------
    if (!(await isAdmin(req))) return bad(401, "Studio key required.");

    if (path === "/config" && req.method === "POST") {
      const b = await req.json().catch(() => ({}));
      const pub = { paypal: clip(b.paypal, 200), zelle: clip(b.zelle, 80), email: clip(b.email, 160), reel: clip(b.reel, 500), goal: Number(b.goal) || 5000, start: clip(b.start, 10) };
      await sql`update public.biz_plans set model = jsonb_set(model, '{public}', ${sql.json(pub)}) where slug = ${PLAN}`;
      return j({ ok: true, config: pub });
    }
    if (path === "/pipeline" && req.method === "GET") {
      const rows = await sql`select id, kind, name, email, phone, org, city, detail, est_value, status, source, created_at
        from public.biz_leads where plan_slug = ${PLAN} order by created_at desc limit 2000`;
      return j({ rows });
    }
    if (path === "/warm" && req.method === "GET") {
      const rows = await sql`select id, plan_slug, kind, name, email, phone, org, city, status, source, created_at
        from public.biz_leads where plan_slug <> ${PLAN} and coalesce(status,'') not in ('test','spam','lost')
        and (city ilike '%houston%' or city is null) and coalesce(email,'') not ilike '%example.com' order by created_at desc limit 300`;
      return j({ rows });
    }
    if (path === "/lead" && req.method === "POST") {
      const b = await req.json().catch(() => ({}));
      const p = PKGS[clip(b.pkg, 20)] || PKGS.starter;
      const st = STAGES.has(clip(b.status, 20)) ? clip(b.status, 20) : "prospect";
      const [row] = await sql`insert into public.biz_leads (plan_slug, kind, name, email, phone, org, city, detail, est_value, status, source)
        values (${PLAN}, ${clip(b.kind, 40) || p.kind}, ${clip(b.name, 120) || clip(b.org, 120) || "Unknown"}, ${clip(b.email, 160) || null}, ${clip(b.phone, 40) || null},
        ${clip(b.org, 160) || null}, ${clip(b.city, 80) || "Houston"}, ${sql.json({ ...(b.detail || {}), pkg: Object.keys(PKGS).find((k) => PKGS[k] === p), paid: 0 })},
        ${p.price}, ${st}, ${clip(b.source, 80) || "console"}) returning id`;
      return j({ ok: true, id: row.id });
    }
    if (path === "/lead" && req.method === "PATCH") {
      const id = url.searchParams.get("id") || "";
      if (!/^[0-9a-f-]{36}$/.test(id)) return bad(400, "Bad id");
      const b = await req.json().catch(() => ({}));
      const st = b.status && STAGES.has(b.status) ? b.status : null;
      const est = typeof b.est_value === "number" ? b.est_value : null;
      const patch = b.detail && typeof b.detail === "object" ? b.detail : {};
      const [row] = await sql`update public.biz_leads set
        status = coalesce(${st}, status), est_value = coalesce(${est}, est_value),
        detail = coalesce(detail, '{}'::jsonb) || ${sql.json(patch)}
        where id = ${id} and plan_slug = ${PLAN} returning id, status, est_value, detail`;
      return row ? j({ ok: true, row }) : bad(404, "Not found");
    }
    if (path === "/import" && req.method === "POST") {
      const b = await req.json().catch(() => ({}));
      const list = Array.isArray(b.rows) ? b.rows.slice(0, 1000) : [];
      let added = 0;
      for (const r of list) {
        const key = clip(r.osm || r.key, 80);
        if (key) {
          const ex = await sql`select 1 from public.biz_leads where plan_slug = ${PLAN} and detail->>'key' = ${key} limit 1`;
          if (ex.length) continue;
        }
        await sql`insert into public.biz_leads (plan_slug, kind, name, phone, email, org, city, detail, est_value, status, source)
          values (${PLAN}, ${clip(r.cat, 40) || "prospect"}, ${clip(r.name, 160) || "Unknown"}, ${clip(r.phone, 40) || null}, ${clip(r.email, 160) || null}, ${clip(r.name, 160)},
          ${clip(r.city, 80) || "Houston"}, ${sql.json({ key, website: clip(r.website, 300), instagram: clip(r.instagram, 200), address: clip(r.address, 200), lat: r.lat, lon: r.lon, pkg: "starter", paid: 0 })},
          250, 'prospect', ${clip(r.source, 60) || "openstreetmap"})`;
        added++;
      }
      return j({ ok: true, added });
    }
    return bad(404, "Unknown route");
  } catch (e) {
    return bad(500, String((e as Error).message || e));
  }
});
