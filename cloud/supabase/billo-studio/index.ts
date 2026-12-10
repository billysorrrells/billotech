// billo-studio — BilloTech AI Promo Studio backend (BILLO BINDER, one OS).
// Writes every order, music-video request and Houston prospect into public.biz_leads (plan_slug = 'promo-studio').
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
const PKGS: Record<string, { name: string; price: number; kind: string }> = {
  starter: { name: "Starter Reel", price: 250, kind: "order" },
  show: { name: "Show Promo Kit", price: 400, kind: "order" },
  monthly: { name: "Monthly", price: 750, kind: "order" },
  event: { name: "Event Launch", price: 1500, kind: "order" },
  visualizer: { name: "Music Visualizer", price: 300, kind: "music-video" },
  lyric: { name: "Lyric Video", price: 350, kind: "music-video" },
  mv: { name: "AI Music Video", price: 1200, kind: "music-video" },
};
const STAGES = new Set(["prospect", "dm-sent", "replied", "new", "paid", "brief", "rendering", "delivered", "monthly", "lost"]);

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
        song: clip(b.song, 500), artist: clip(b.artist, 160), bpm: clip(b.bpm, 10), paid: 0,
      };
      await sql`insert into public.biz_leads (plan_slug, kind, name, email, phone, org, city, detail, est_value, status, source)
        values (${PLAN}, ${p.kind}, ${name}, ${email}, ${clip(b.phone, 40) || null}, ${biz || null}, ${clip(b.city, 80) || "Houston"},
        ${sql.json(detail)}, ${p.price}, 'new', 'billotech/studio')`;
      return j({ ok: true, id: code, package: p.name, price: p.price });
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
