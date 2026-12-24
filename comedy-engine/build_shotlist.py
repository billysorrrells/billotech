#!/usr/bin/env python3
"""Generate a previs shot list for every planned act-out and write it to BILLO comedy_shotlist."""
import json, os, urllib.request

URL = "https://hnzekejoaamsnmtqtwie.supabase.co"
KEY = os.environ.get("BILLO_SUPABASE_ANON",
    "eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJpc3MiOiJzdXBhYmFzZSIsInJlZiI6ImhuemVrZWpvYWFtc25tdHF0d2llIiwicm9sZSI6ImFub24iLCJpYXQiOjE3ODg3NjIzMTEsImV4cCI6MjEwNDMzODMxMX0.82MAYiPCQ7ghkI223QuO6CG9PorflO0vJGZmgRckCNM")

def req(path, method="GET", body=None):
    r = urllib.request.Request(f"{URL}/rest/v1/{path}",
        headers={"apikey": KEY, "Authorization": f"Bearer {KEY}", "Accept": "application/json",
                 "Content-Type": "application/json", "Prefer": "resolution=merge-duplicates"},
        method=method)
    if body is not None:
        r.data = json.dumps(body).encode()
    with urllib.request.urlopen(r, timeout=30) as resp:
        return json.load(resp) if resp.status != 204 else []

# a reusable shot grammar: every act-out gets the same 6-beat structure, framed by its premise
GRAMMAR = [
    ("wide",   "dolly",      "Establish the world — the scene's setting in one wide frame"),
    ("medium", "push-in",    "The situation is introduced; Billy's POV enters the story"),
    ("close-up","static",    "The turn — the detail that makes the joke land"),
    ("insert", "static",     "The object / prop that carries the punchline"),
    ("medium", "handheld",   "The reaction / the crowd hits the laugh"),
    ("close-up","orbit",     "The button — final beat, freeze on the money frame"),
]
TRANS = ["cut", "cut", "match-cut", "cut", "cut", "crossfade"]

def main():
    actouts = req("comedy_actouts?select=*&status=eq.planned&order=special_slug,id")
    shots = []
    for a in actouts:
        subject = a.get("scene_notes") or a.get("premise") or a["title"]
        for i, ((st, cm, fr), tr) in enumerate(zip(GRAMMAR, TRANS), 1):
            shots.append({
                "actout_slug": a["slug"], "shot_no": i, "shot_type": st,
                "camera_move": cm, "framing": f"{fr} — {subject}", "duration_s": 3.0,
                "transition": tr,
            })
    # upsert by clearing existing planned shotlists then insert (keep it simple: insert; idempotent by actout+shot)
    print(f"{len(actouts)} act-outs x {len(GRAMMAR)} shots = {len(shots)} shots")
    for chunk in range(0, len(shots), 200):
        req("comedy_shotlist", "POST", shots[chunk:chunk+200])
    print("shotlist written to BILLO comedy_shotlist")
    json.dump(shots, open("shotlist.json", "w"), indent=1, ensure_ascii=False)

if __name__ == "__main__":
    main()
