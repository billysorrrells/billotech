import json,urllib.parse,urllib.request,sys
Q={
 'distribution':'(title:("music distribution") OR subject:("music distribution") OR title:("record distribution") OR subject:("sound recording industry"))',
 'music business':'(title:("music business") OR subject:("music trade"))',
 'record label':'(title:("record label") OR title:("record company") OR title:("independent record"))',
 'royalties':'(title:(royalties) AND (subject:(music) OR title:(music))) OR title:("music publishing")',
 'copyright music':'(title:("copyright and the music marketplace") OR title:("music licensing") OR (title:(copyright) AND title:(music)))',
 'marketing':'(title:("music marketing") OR title:("music promotion") OR title:("record promotion"))',
 'hip hop business':'(title:("hip hop") AND (title:(business) OR title:(industry) OR title:(hustle)))',
 'houston rap':'(title:("houston") AND (title:(rap) OR title:("hip hop")))',
}
fl=['identifier','title','creator','year','mediatype','collection','downloads','licenseurl','subject']
out=[]
for topic,q in Q.items():
  url='https://archive.org/advancedsearch.php?'+urllib.parse.urlencode([('q',f'({q}) AND mediatype:(texts)'),('rows','60'),('output','json'),('sort[]','downloads desc')]+[('fl[]',f) for f in fl])
  d=json.load(urllib.request.urlopen(url,timeout=60))
  for r in d['response']['docs']:
    col=r.get('collection') or []; col=col if isinstance(col,list) else [col]
    access='borrow' if any(c in ('inlibrary','printdisabled','lendinglibrary') for c in col) else 'open'
    out.append(dict(ia_id=r['identifier'],topic=topic,title=(r.get('title') if isinstance(r.get('title'),str) else (r.get('title') or [''])[0])[:300],
      creator=(r.get('creator') if isinstance(r.get('creator'),str) else '; '.join(r.get('creator') or []))[:200],
      year=str(r.get('year') or '')[:4],access=access,downloads=r.get('downloads') or 0,license=r.get('licenseurl') or '',collections=col[:6]))
  print(topic,len(d['response']['docs']),d['response']['numFound'])
seen={};[seen.setdefault(o['ia_id'],o) for o in out]
json.dump(list(seen.values()),open('ia_library.json','w'))
print('unique',len(seen),'open',sum(1 for o in seen.values() if o['access']=='open'))
