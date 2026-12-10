// billo-prose — Pro Se co-parent kit backend (BILLO BINDER, one OS). Uses the existing prose_* tables.
// Public:  GET /directory (Harris County resources + listed attorneys)   GET /law (locked statute text, legal.law_text)
//          POST /join (parent signup -> prose_help_requests)             POST /attorney (attorney application -> prose_attorneys, unlisted)
// Console: GET /admin   PATCH /admin/attorney?id=   PATCH /admin/request?id=      (header x-studio-key, os.app_keys app 'prose')
// No children's names, birth dates or case facts are accepted or stored here. The agreement worksheet stays in the browser.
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

const CORS = {
  "Access-Control-Allow-Origin": "*",
  "Access-Control-Allow-Methods": "GET,POST,PATCH,OPTIONS",
  "Access-Control-Allow-Headers": "content-type,x-studio-key",
  "Access-Control-Max-Age": "86400",
};
const j = (b: unknown, status = 200) => new Response(JSON.stringify(b), { status, headers: { ...CORS, "content-type": "application/json" } });
const bad = (s: number, m: string) => j({ error: m }, s);
const clip = (v: unknown, n = 300) => (typeof v === "string" ? v.trim().slice(0, n) : "");
const isEmail = (e: string) => /^[^@\s]+@[^@\s]+\.[^@\s]+$/.test(e);
async function sha256(s: string) {
  const d = await crypto.subtle.digest("SHA-256", new TextEncoder().encode(s));
  return [...new Uint8Array(d)].map((b) => b.toString(16).padStart(2, "0")).join("");
}
async function isAdmin(req: Request) {
  const k = (req.headers.get("x-studio-key") || "").trim();
  if (!k) return false;
  const r = await sql`select 1 from os.app_keys where app = 'prose' and key_hash = ${await sha256(k)}`;
  return r.length > 0;
}
const SRC = "billysorrells.com/prose";

Deno.serve(async (req) => {
  if (req.method === "OPTIONS") return new Response(null, { headers: CORS });
  const url = new URL(req.url);
  const path = url.pathname.replace(/^.*\/billo-prose/, "") || "/";
  try {
    if (path === "/" || path === "/health") return j({ ok: true, service: "billo-prose" });

    if (path === "/directory" && req.method === "GET") {
      const directory = await sql`select kind, name, url, notes, verified_at from public.prose_help_directory where county = 'TX-HARRIS' order by kind, name`;
      const attorneys = await sql`select full_name, firm, practice_areas, counties, limited_scope from public.prose_attorneys where listed and consent_on_file order by full_name`;
      return j({ directory, attorneys });
    }
    if (path === "/law" && req.method === "GET") {
      const rows = await sql`select t.id, t.cite, t.section, t.heading, t.pdf_page_start page, t.body, t.body_sha256 sha, s.url, s.rendered_on, s.file_sha256
        from legal.law_text t join legal.law_source s on s.id = t.source_id where t.source_id = 'familycode.pdf' and t.id like 'TX-FC-%' order by t.section`;
      return j({ rows });
    }

    if (path === "/join" && req.method === "POST") {
      const b = await req.json().catch(() => ({}));
      if (clip(b.website)) return j({ ok: true });
      const name = clip(b.name, 120), email = clip(b.email, 160).toLowerCase();
      if (!name || !isEmail(email)) return bad(400, "Your name and a valid email are required.");
      const [{ n }] = await sql`select count(*)::int n from public.prose_help_requests where source = ${SRC} and lower(contact_email) = ${email} and created_at > now() - interval '1 day'`;
      if (n >= 3) return j({ ok: true, repeat: true });
      const details = JSON.stringify({
        role: clip(b.role, 20), stage: clip(b.stage, 40), both_agree: !!b.both_agree, wants_attorney_review: !!b.wants_review,
        other_parent_invited: !!b.invited, note: clip(b.note, 600),
      });
      await sql`insert into public.prose_help_requests (user_id, kind, details, status, contact_name, contact_phone, contact_email, county, source)
        values (null, 'coparent-kit', ${details}, 'open', ${name}, ${clip(b.phone, 40) || null}, ${email}, 'TX-HARRIS', ${SRC})`;
      return j({ ok: true });
    }

    if (path === "/attorney" && req.method === "POST") {
      const b = await req.json().catch(() => ({}));
      if (clip(b.website)) return j({ ok: true });
      const name = clip(b.full_name, 160), email = clip(b.email, 160).toLowerCase(), bar = clip(b.bar_number, 20).replace(/\D/g, "");
      if (!name || !isEmail(email) || bar.length < 6) return bad(400, "Full name, email and State Bar of Texas number are required.");
      if (!b.consent) return bad(400, "Consent to be listed is required.");
      const ex = await sql`select 1 from public.prose_attorneys where bar_number = ${bar} limit 1`;
      if (ex.length) return j({ ok: true, repeat: true });
      const counties = (Array.isArray(b.counties) ? b.counties : ["Harris"]).map((c: unknown) => clip(c, 40)).filter(Boolean).slice(0, 12);
      await sql`insert into public.prose_attorneys (full_name, bar_number, firm, practice_areas, counties, intake_email, limited_scope, consent_on_file, listed, notes)
        values (${name}, ${bar}, ${clip(b.firm, 160) || null}, ${["family", "agreed-sapcr"]}, ${counties}, ${email}, ${!!b.limited_scope}, true, false,
        ${"Applied via " + SRC + ". Flat fee / notes: " + clip(b.fee_note, 400) + " | Phone: " + clip(b.phone, 40) + " | Bar number NOT yet verified against texasbar.com."})`;
      return j({ ok: true });
    }

    // ---------- console ----------
    if (!path.startsWith("/admin")) return bad(404, "Unknown route");
    if (!(await isAdmin(req))) return bad(401, "Console key required.");
    if (path === "/admin" && req.method === "GET") {
      const requests = await sql`select id, kind, details, status, contact_name, contact_phone, contact_email, created_at from public.prose_help_requests where source = ${SRC} order by created_at desc limit 1000`;
      const attorneys = await sql`select id, full_name, bar_number, firm, counties, intake_email, limited_scope, consent_on_file, listed, notes, created_at from public.prose_attorneys order by created_at desc limit 500`;
      return j({ requests, attorneys });
    }
    const id = url.searchParams.get("id") || "";
    if (!/^[0-9a-f-]{36}$/.test(id)) return bad(400, "Bad id");
    const b = await req.json().catch(() => ({}));
    if (path === "/admin/attorney" && req.method === "PATCH") {
      const [r] = await sql`update public.prose_attorneys set listed = ${!!b.listed}, notes = coalesce(notes,'') || ${b.listed ? " | Bar verified + listed " + new Date().toISOString().slice(0, 10) : " | Unlisted " + new Date().toISOString().slice(0, 10)} where id = ${id} returning id, listed`;
      return r ? j({ ok: true, row: r }) : bad(404, "Not found");
    }
    if (path === "/admin/request" && req.method === "PATCH") {
      const st = ["open", "matched", "closed"].includes(b.status) ? b.status : "open";
      const [r] = await sql`update public.prose_help_requests set status = ${st} where id = ${id} and source = ${SRC} returning id, status`;
      return r ? j({ ok: true, row: r }) : bad(404, "Not found");
    }
    return bad(404, "Unknown route");
  } catch (e) {
    return bad(500, String((e as Error).message || e));
  }
});
