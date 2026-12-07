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

def sentinel_image(lon, lat, days="30", size_km="4"):
    """Download a true-color satellite image (least cloudy in the window) as a PNG."""
    from sentinelhub import SHConfig, SentinelHubRequest, DataCollection, MimeType, BBox, CRS, bbox_to_dimensions, MosaickingOrder
    cfg = SHConfig(); cfg.sh_client_id = key("SH_CLIENT_ID"); cfg.sh_client_secret = key("SH_CLIENT_SECRET")
    lon, lat, half = float(lon), float(lat), float(size_km) / 222.0
    bbox = BBox((lon - half, lat - half, lon + half, lat + half), CRS.WGS84)
    end = dt.date.today(); start = end - dt.timedelta(days=int(days))
    script = """//VERSION=3
function setup(){return {input:["B04","B03","B02"],output:{bands:3}}}
function evaluatePixel(s){return [2.5*s.B04,2.5*s.B03,2.5*s.B02]}"""
    req = SentinelHubRequest(evalscript=script, input_data=[SentinelHubRequest.input_data(DataCollection.SENTINEL2_L2A,
            time_interval=(str(start), str(end)), mosaicking_order=MosaickingOrder.LEAST_CC)],
            responses=[SentinelHubRequest.output_response("default", MimeType.PNG)], bbox=bbox,
            size=bbox_to_dimensions(bbox, resolution=10), config=cfg)
    img = req.get_data()[0]
    from PIL import Image
    out = os.path.join(os.environ.get("OZ_HOME", "."), "data", "images")
    os.makedirs(out, exist_ok=True)
    path = os.path.join(out, f"sentinel_{lat:.4f}_{lon:.4f}_{end}.png")
    Image.fromarray(img).save(path)
    print(f"saved {path}  ({img.shape[1]}x{img.shape[0]} px, 10 m/px, {start} → {end}, least cloudy)")

def ships(lat1, lon1, lat2, lon2, seconds="60"):
    """Live ship positions (AIS) inside a box for N seconds, via AISStream (free key)."""
    import asyncio, websockets
    async def go():
        sub = {"APIKey": key("AISSTREAM_API_KEY"), "BoundingBoxes": [[[float(lat1), float(lon1)], [float(lat2), float(lon2)]]],
               "FilterMessageTypes": ["PositionReport", "ShipStaticData"]}
        seen = {}
        async with websockets.connect("wss://stream.aisstream.io/v0/stream") as ws:
            await ws.send(json.dumps(sub))
            end = asyncio.get_event_loop().time() + float(seconds)
            while asyncio.get_event_loop().time() < end:
                try: msg = json.loads(await asyncio.wait_for(ws.recv(), timeout=max(0.1, end - asyncio.get_event_loop().time())))
                except asyncio.TimeoutError: break
                meta = msg.get("MetaData", {}); mmsi = meta.get("MMSI")
                if not mmsi: continue
                row = seen.setdefault(mmsi, {"mmsi": mmsi})
                row.update({"name": (meta.get("ShipName") or row.get("name") or "").strip(), "lat": meta.get("latitude"), "lon": meta.get("longitude"), "time": meta.get("time_utc")})
                pr = msg.get("Message", {}).get("PositionReport")
                if pr: row.update({"knots": pr.get("Sog"), "course": pr.get("Cog")})
                sd = msg.get("Message", {}).get("ShipStaticData")
                if sd: row.update({"type": sd.get("Type"), "destination": (sd.get("Destination") or "").strip(), "callsign": sd.get("CallSign")})
        return list(seen.values())
    rows = asyncio.run(go())
    print(f"{len(rows)} vessels seen")
    out(rows)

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
