"""Oz helper commands that wrap the vendored client libraries."""
import os, sys, json, urllib.parse, datetime as dt
import requests

def out(x): print(json.dumps(x, indent=2, default=str))
def key(name):
    v = os.environ.get(name)
    if not v: sys.exit(f"Oz: set {name} in oz.keys")
    return v

def sentinel(lon, lat, days="30"):
    from sentinelhub import SHConfig, SentinelHubCatalog, BBox, CRS, DataCollection
    cfg = SHConfig(); cfg.sh_client_id = key("SH_CLIENT_ID"); cfg.sh_client_secret = key("SH_CLIENT_SECRET")
    lon, lat, d = float(lon), float(lat), 0.02
    end = dt.date.today(); start = end - dt.timedelta(days=int(days))
    cat = SentinelHubCatalog(config=cfg)
    res = cat.search(DataCollection.SENTINEL2_L2A, bbox=BBox((lon-d, lat-d, lon+d, lat+d), CRS.WGS84),
                     time=(str(start), str(end)), fields={"include": ["id", "properties.datetime", "properties.eo:cloud_cover"]})
    out(list(res))

def w3w(q):
    import what3words
    g = what3words.Geocoder(key("W3W_API_KEY"))
    if "," in q and q.replace(",", "").replace(".", "").replace("-", "").replace(" ", "").isdigit():
        lat, lng = map(float, q.split(",")); out(g.convert_to_3wa(what3words.Coordinates(lat, lng)))
    else: out(g.convert_to_coordinates(q))

def flights(call=None):
    from FlightRadarAPI import FlightRadar24API
    api = FlightRadar24API()
    fl = api.get_flights()
    if call: fl = [f for f in fl if (f.callsign or "").upper().startswith(call.upper())]
    out([{"callsign": f.callsign, "reg": f.registration, "type": f.aircraft_code, "lat": f.latitude,
          "lon": f.longitude, "alt_ft": f.altitude, "kt": f.ground_speed,
          "from": f.origin_airport_iata, "to": f.destination_airport_iata} for f in fl[:200]])

def intelx(term):
    from intelxapi import intelx as IX
    ix = IX(key("INTELX_API_KEY")); out(ix.search(term, maxresults=50))

def hibp(email):
    r = requests.get(f"https://haveibeenpwned.com/api/v3/breachedaccount/{urllib.parse.quote(email)}",
                     params={"truncateResponse": "false"},
                     headers={"hibp-api-key": key("HIBP_API_KEY"), "user-agent": "Oz"}, timeout=30)
    if r.status_code == 404: print("No breaches found."); return
    r.raise_for_status(); out([{"name": b["Name"], "date": b["BreachDate"], "data": b["DataClasses"]} for b in r.json()])

def dork(domain):
    qs = [f"site:{domain} filetype:pdf", f"site:{domain} filetype:xlsx OR filetype:docx",
          f"site:{domain} inurl:admin OR inurl:login", f"site:{domain} intitle:\"index of\"",
          f"site:{domain} ext:env OR ext:log OR ext:bak", f"site:*.{domain} -www"]
    for q in qs: print(f"{q}\n  https://www.google.com/search?q={urllib.parse.quote(q)}")

def ahmia(*q):
    print("https://ahmia.fi/search/?q=" + urllib.parse.quote(" ".join(q)))

if __name__ == "__main__":
    fn = globals().get(sys.argv[1]) if len(sys.argv) > 1 else None
    if not fn: sys.exit("usage: oz <sentinel|w3w|flights|intelx|hibp|dork|ahmia> ...")
    fn(*sys.argv[2:])
