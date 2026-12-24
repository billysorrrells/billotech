#!/usr/bin/env python3
"""
build_actouts — read the act-out map from BILLO and emit the AI build manifest.

Usage:
    python3 build_actouts.py [--status planned,scripted] [--out build_manifest.json]

Pulls comedy_actouts + comedy_specials from BILLO, turns every joke/story into a
Seedance 2.0 scene prompt, and writes:
  - <out>.json      full build manifest (actout, premise, prompt, timestamps)
  - <out>.prompts.txt  copy-paste prompt list for the generator

The act-out map lives in BILLO (comedy_actouts). This is the wire from DB -> build.
"""
import json, os, sys, argparse, urllib.request

SUPABASE_URL = "https://hnzekejoaamsnmtqtwie.supabase.co"
ANON_KEY = os.environ.get(
    "BILLO_SUPABASE_ANON",
    "eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJpc3MiOiJzdXBhYmFzZSIsInJlZiI6ImhuemVrZWpvYWFtc25tdHF0d2llIiwicm9sZSI6ImFub24iLCJpYXQiOjE3ODg3NjIzMTEsImV4cCI6MjEwNDMzODMxMX0.82MAYiPCQ7ghkI223QuO6CG9PorflO0vJGZmgRckCNM",
)

def get(path):
    req = urllib.request.Request(
        f"{SUPABASE_URL}/rest/v1/{path}",
        headers={
            "apikey": ANON_KEY,
            "Authorization": f"Bearer {ANON_KEY}",
            "Accept": "application/json",
        },
    )
    with urllib.request.urlopen(req, timeout=30) as r:
        return json.load(r)

def prompt_for(a):
    """Turn an act-out row into a Seedance 2.0 bilingual scene prompt."""
    title = a["title"]
    premise = a.get("premise") or ""
    notes = a.get("scene_notes") or ""
    parts = [title]
    if premise:
        parts.append(premise)
    if notes:
        parts.append(notes)
    body = ". ".join(p for p in parts if p).rstrip(".")
    return (
        f"Billy Sorrells comedy act-out scene: {body}. "
        f"Stylized cinematic recreation, comedy tone, no logos, no real person's face, "
        f"16:9, high contrast, punchy cut. / "
        f"喜剧小品画面：{body}。风格化电影感，喜剧调性，无水印，16:9，高对比，快切。"
    )

def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--status", default="planned,scripted")
    ap.add_argument("--out", default="build_manifest")
    args = ap.parse_args()

    actouts = get("comedy_actouts?select=*&order=special_slug,id")
    specials = {s["slug"]: s["name"] for s in get("comedy_specials?select=slug,name")}

    statuses = {s.strip() for s in args.status.split(",")}
    rows = [a for a in actouts if a["status"] in statuses]

    manifest = []
    for a in rows:
        manifest.append({
            "actout_slug": a["slug"],
            "special": specials.get(a["special_slug"], a["special_slug"]),
            "title": a["title"],
            "premise": a.get("premise"),
            "source_start_s": a.get("source_start_s"),
            "source_end_s": a.get("source_end_s"),
            "status": a["status"],
            "scene_notes": a.get("scene_notes"),
            "seedance_prompt": prompt_for(a),
        })

    with open(f"{args.out}.json", "w") as f:
        json.dump(manifest, f, indent=1, ensure_ascii=False)

    with open(f"{args.out}.prompts.txt", "w") as f:
        for m in manifest:
            f.write(f"### {m['title']}  [{m['special']}]  ({m['actout_slug']})\n")
            f.write(m["seedance_prompt"] + "\n\n")

    print(f"{len(manifest)} act-outs -> {args.out}.json + {args.out}.prompts.txt")
    for m in manifest:
        print(f"  [{m['status']:8s}] {m['title']:30s} <- {m['special']}")

if __name__ == "__main__":
    main()
