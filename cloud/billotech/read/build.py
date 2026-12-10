import html, json, os, sys, datetime
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from articles import A
SITE="https://billysorrells.com"; D="2026-12-10"; HERE=os.path.dirname(os.path.abspath(__file__)); e=html.escape
CSS=""":root{--k:#000;--p1:#0D0D10;--p2:#141418;--ln:rgba(255,255,255,.10);--ln2:rgba(255,255,255,.18);--tx:#F3F3F3;--dim:#A1A1A1;--teal:#2DD6AE;--ink:#041714}
html,body{background:var(--k);color:var(--tx);margin:0;font:17px/1.65 Outfit,system-ui,sans-serif}*{box-sizing:border-box}a{color:var(--teal)}
.ab{position:sticky;top:0;z-index:50;display:flex;align-items:center;gap:10px;padding:0 14px;height:56px;border-bottom:1px solid var(--ln2);background:#000}
.ab-name{font:400 20px/1 Anton,Impact,sans-serif;text-transform:uppercase;color:var(--tx);text-decoration:none}.ab-name em{font-style:normal;color:var(--teal)}.sp{flex:1}
.b{border:1px solid var(--ln2);color:var(--tx);padding:10px 14px;font:600 12px Outfit,sans-serif;letter-spacing:.06em;text-transform:uppercase;text-decoration:none;display:inline-flex;white-space:nowrap}.b.pri{background:var(--teal);color:var(--ink);border-color:var(--teal)}
.kick{font:500 11px "JetBrains Mono",monospace;letter-spacing:.14em;text-transform:uppercase;color:var(--teal)}
.pg{max-width:760px;margin:0 auto;padding:0 18px}.wide{max-width:1080px}
h1{font:400 clamp(34px,6.4vw,62px)/.98 Anton,Impact,sans-serif;text-transform:uppercase;margin:12px 0 0}
h2{font:400 clamp(22px,3.4vw,30px)/1.05 Anton,Impact,sans-serif;text-transform:uppercase;margin:38px 0 8px}
.dek{color:var(--dim);font-size:clamp(18px,2vw,21px);margin:16px 0 0}.by{font:12px "JetBrains Mono",monospace;color:var(--dim);letter-spacing:.06em;margin-top:18px;text-transform:uppercase}
.hero{width:100%;height:auto;border:1px solid var(--ln);margin-top:26px;display:block}
p{margin:0 0 14px}.cta{border:1px solid var(--teal);background:var(--p1);padding:22px;margin:40px 0;display:grid;gap:12px}
.cta b{font:400 24px/1.05 Anton,Impact,sans-serif;text-transform:uppercase}
.grid{display:grid;grid-template-columns:repeat(auto-fill,minmax(280px,1fr));gap:1px;background:var(--ln);border:1px solid var(--ln);margin:22px 0}
.card{background:var(--k);padding:18px;display:flex;flex-direction:column;gap:8px;text-decoration:none;color:var(--tx)}.card b{font:400 20px/1.1 Anton,Impact,sans-serif;text-transform:uppercase}.card span{color:var(--dim);font-size:14.5px}.card i{font-style:normal;color:var(--teal);font:600 11px Outfit;letter-spacing:.08em;text-transform:uppercase;margin-top:auto}
footer{border-top:1px solid var(--ln);padding:24px 0 44px;color:var(--dim);font-size:13.5px;margin-top:40px}"""
HEAD='<link rel="preconnect" href="https://fonts.googleapis.com"><link rel="preconnect" href="https://fonts.gstatic.com" crossorigin><link href="https://fonts.googleapis.com/css2?family=Anton&family=Outfit:wght@400;500;600&family=JetBrains+Mono:wght@400;500&display=swap" rel="stylesheet">'
BAR='<header class="ab"><a class="ab-name" href="/billotech/">Billo<em>Tech</em></a><a class="kick" style="color:var(--dim);text-decoration:none" href="/billotech/read/">Read</a><span class="sp"></span><a class="b" href="/billotech/agents/">All tools</a><a class="b pri" href="/billotech/pro/#start">Join free</a></header>'
FOOT='<footer class="pg"><p>BilloTech is the technology arm of Billy Sorrells Entertainment. Free means free: if it runs on your machine, it costs nothing. <a href="/billotech/">See every tool</a> · <a href="/">Billy Sorrells</a> · <a href="/tickets/">Tickets</a> · <a href="/book/">Book Billy</a></p></footer><script src="/billotech/pulse.js" defer></script>'
def utm(p,c): 
    a,_,h=p.partition('#'); return a+("&" if "?" in a else "?")+"utm_source=read&utm_medium=article&utm_campaign="+c+("#"+h if h else "")
def page(a,i):
    url=f"{SITE}/billotech/read/{a['slug']}/"; nxt=[A[(i+k)%len(A)] for k in (1,2,3)]
    ld={"@context":"https://schema.org","@graph":[{"@type":"Article","headline":a["title"],"description":a["dek"],"datePublished":D,"dateModified":D,"mainEntityOfPage":url,
        "author":{"@type":"Person","name":"Billy Sorrells","url":SITE+"/"},"publisher":{"@type":"Organization","name":"BilloTech","url":SITE+"/billotech/"},
        "about":{"@type":"SoftwareApplication","name":a["tool"],"url":SITE+a["path"],"applicationCategory":"WebApplication","operatingSystem":"Web"},**({"image":SITE+a["img"]} if a["img"] else {})},
        {"@type":"BreadcrumbList","itemListElement":[{"@type":"ListItem","position":1,"name":"BilloTech","item":SITE+"/billotech/"},{"@type":"ListItem","position":2,"name":"Read","item":SITE+"/billotech/read/"},{"@type":"ListItem","position":3,"name":a["tool"],"item":url}]}]}
    body="".join(f"<h2>{e(h)}</h2>"+"".join(f"<p>{e(p)}</p>" for p in ps) for h,ps in a["body"])
    img=f'<img class="hero" src="{a["img"]}" alt="{e(a["tool"])} on screen" width="640" height="400" loading="eager">' if a["img"] else ""
    og=f'<meta property="og:image" content="{SITE+a["img"]}">' if a["img"] else ""
    return f'''<!doctype html><html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>{e(a["title"])} | BilloTech</title><meta name="description" content="{e(a["dek"])}"><link rel="canonical" href="{url}">
<meta property="og:type" content="article"><meta property="og:title" content="{e(a["title"])}"><meta property="og:description" content="{e(a["dek"])}"><meta property="og:url" content="{url}">{og}
<link rel="alternate" type="application/rss+xml" title="BilloTech Read" href="/billotech/read/feed.xml">{HEAD}<style>{CSS}</style>
<script type="application/ld+json">{json.dumps(ld)}</script></head><body>{BAR}
<main class="pg"><article><p class="kick" style="margin-top:34px">{e(a["tool"])}</p><h1>{e(a["title"])}</h1><p class="dek">{e(a["dek"])}</p><p class="by">By Billy Sorrells · BilloTech · December 10, 2026</p>{img}
{body}
<div class="cta"><b>{e(a["tool"])}</b><span style="color:var(--dim)">It's live now. Open it and try it.</span><div style="display:flex;gap:8px;flex-wrap:wrap"><a class="b pri" href="{utm(a["path"],a["agent"])}">{e(a["cta"])}</a><a class="b" href="/billotech/agents/">See every tool</a></div></div></article>
<p class="kick">Keep reading</p><div class="grid">{"".join(f'<a class="card" href="/billotech/read/{n["slug"]}/"><b>{e(n["title"])}</b><span>{e(n["tool"])}</span><i>Read →</i></a>' for n in nxt)}</div></main>{FOOT}</body></html>'''
for i,a in enumerate(A):
    os.makedirs(os.path.join(HERE,a["slug"]),exist_ok=True); open(os.path.join(HERE,a["slug"],"index.html"),"w").write(page(a,i))
ld={"@context":"https://schema.org","@type":"Blog","name":"BilloTech Read","url":SITE+"/billotech/read/","blogPost":[{"@type":"BlogPosting","headline":a["title"],"url":f"{SITE}/billotech/read/{a['slug']}/","datePublished":D} for a in A]}
open(os.path.join(HERE,"index.html"),"w").write(f'''<!doctype html><html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>BilloTech Read · what each tool does and why it exists</title><meta name="description" content="Plain write-ups on every BilloTech tool: what it does, who it's for and how to get it. Built by comedian Billy Sorrells in Houston."><link rel="canonical" href="{SITE}/billotech/read/">
<link rel="alternate" type="application/rss+xml" title="BilloTech Read" href="/billotech/read/feed.xml">{HEAD}<style>{CSS}</style><script type="application/ld+json">{json.dumps(ld)}</script></head><body>{BAR}
<main class="pg wide"><p class="kick" style="margin-top:34px">BilloTech · Read</p><h1>What each tool does,<br>and why it exists.</h1><p class="dek">A comedian in Houston built a studio's worth of tools because renting them never made sense. These are the write-ups, one tool at a time.</p>
<div class="grid">{"".join(f'<a class="card" href="/billotech/read/{a["slug"]}/"><span class="kick">{e(a["tool"])}</span><b>{e(a["title"])}</b><span>{e(a["dek"])}</span><i>Read →</i></a>' for a in A)}</div></main>{FOOT}</body></html>''')
items="".join(f'<item><title>{e(a["title"])}</title><link>{SITE}/billotech/read/{a["slug"]}/</link><guid>{SITE}/billotech/read/{a["slug"]}/</guid><description>{e(a["dek"])}</description><pubDate>Thu, 10 Dec 2026 06:00:00 GMT</pubDate></item>' for a in A)
open(os.path.join(HERE,"feed.xml"),"w").write(f'<?xml version="1.0" encoding="UTF-8"?><rss version="2.0"><channel><title>BilloTech Read</title><link>{SITE}/billotech/read/</link><description>Write-ups on every BilloTech tool, by Billy Sorrells.</description>{items}</channel></rss>')
json.dump([a["slug"] for a in A],open(os.path.join(HERE,"slugs.json"),"w")); print(len(A),"articles")
