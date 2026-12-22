#!/usr/bin/env python3
"""Master a set using its laugh map: boost the top laughs, then loudnorm to -16 LUFS."""
import json, subprocess, sys, os

def sweeten(wav, laugh_map, out, top_n=15, boost_db=2.5, window=2.0):
    d = json.load(open(laugh_map))
    laughs = sorted(d['laughs'], key=lambda x: -x['db'])[:top_n]
    # build volume filter chain: boost each top laugh region
    filt = []
    for l in laughs:
        t0 = max(0, l['peak'] - window/2); t1 = l['peak'] + window/2
        filt.append(f"volume={boost_db}dB:enable='between(t,{t0:.2f},{t1:.2f})'")
    filt.append("loudnorm=I=-16:TP=-1.5:LRA=11")
    chain = ",".join(filt)
    r = subprocess.run(["ffmpeg","-y","-i",wav,"-af",chain,"-ar","48000",out],
                       capture_output=True, text=True)
    return r.returncode == 0, chain

if __name__ == "__main__":
    wav, mapp, out = sys.argv[1], sys.argv[2], sys.argv[3]
    ok, chain = sweeten(wav, mapp, out)
    print("OK" if ok else "FAIL", "| filters:", len(chain.split(',')), "stages")
    if ok:
        print("output:", out, os.path.getsize(out), "bytes")
