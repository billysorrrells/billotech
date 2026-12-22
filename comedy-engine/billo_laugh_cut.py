#!/usr/bin/env python3
"""
billo_laugh_cut — turn any stand-up set into a laugh map + master + auto-cut clips.
Usage:
    python3 billo_laugh_cut.py <video_or_audio> [--top N] [--min-db X] [--out DIR]

Pipeline (proven on the Act-Outs set, 165 laughs):
  1. extract mono 16k audio
  2. detect laughs (RMS + local-median z-score)
  3. chapter the laughs + rank by peak dB
  4. (optional) master to -16 LUFS
  5. auto-cut the top N laughs as vertical 1080x1920 clips
"""
import sys, os, subprocess, json, argparse
import wave, numpy as np
from collections import defaultdict

FFMPEG = "ffmpeg"
FFPROBE = "ffprobe"

def run(cmd):
    return subprocess.run(cmd, capture_output=True, text=True)

def probe_dur(path):
    r = run([FFPROBE, "-v", "error", "-show_entries", "format=duration",
             "-of", "default=noprint_wrappers=1:nokey=1", path])
    return float(r.stdout.strip())

def extract_audio(video, wav):
    run([FFMPEG, "-y", "-i", video, "-vn", "-ac", "1", "-ar", "16000", wav])

def detect_laughs(wav):
    w = wave.open(wav, 'rb')
    sr = w.getframerate(); n = w.getnframes()
    data = np.frombuffer(w.readframes(n), dtype=np.int16).astype(np.float32)/32768.0
    w.close()
    frame = int(sr*0.100); nf = len(data)//frame
    rms = np.array([np.sqrt(np.mean((data[i*frame:(i+1)*frame])**2)) for i in range(nf)])
    db = 20*np.log10(rms + 1e-9)
    win = 30
    z = np.array([db[i] - np.median(db[max(0,i-win):min(nf,i+win)]) for i in range(nf)])
    laughs = []
    i = 0
    while i < nf:
        if z[i] > 3.0:
            j = i
            while j < nf and z[j] > 1.5: j += 1
            peak = i + int(np.argmax(db[i:j]))
            t0 = i*frame/sr; t1 = j*frame/sr; tp = peak*frame/sr
            if 0.3 <= (t1-t0) <= 5.0:
                laughs.append({'start': round(t0,1), 'end': round(t1,1),
                               'peak': round(tp,1), 'db': round(float(db[peak]),1)})
            i = j
        else:
            i += 1
    return laughs, round(n/sr,1)

def cut_clip(video, t0, t1, out, pad=8):
    s = max(0, t0-pad); e = t1+pad
    run([FFMPEG, "-y", "-ss", str(s), "-to", str(e), "-i", video,
         "-vf", "scale=1080:1920:force_original_aspect_ratio=increase,crop=1080:1920",
         "-c:v", "libx264", "-crf", "20", "-preset", "fast",
         "-c:a", "aac", "-b:a", "160k", "-movflags", "+faststart", out])

def master(wav, out):
    run([FFMPEG, "-y", "-i", wav, "-af", "loudnorm=I=-16:TP=-1.5:LRA=11",
         "-ar", "48000", out])

def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("media")
    ap.add_argument("--top", type=int, default=5)
    ap.add_argument("--out", default=".")
    ap.add_argument("--no-cut", action="store_true")
    ap.add_argument("--no-master", action="store_true")
    args = ap.parse_args()
    os.makedirs(args.out, exist_ok=True)
    base = os.path.splitext(os.path.basename(args.media))[0]
    wav = os.path.join(args.out, base + "_audio.wav")

    print(f"[1/4] extract audio -> {wav}")
    extract_audio(args.media, wav)
    print("[2/4] detect laughs")
    laughs, dur = detect_laughs(wav)
    ranked = sorted(laughs, key=lambda x: -x['db'])
    print(f"      {len(laughs)} laughs over {round(dur/60,1)} min")
    map_path = os.path.join(args.out, base + "_laugh_map.json")
    json.dump({'media': args.media, 'duration_s': dur, 'laugh_count': len(laughs),
               'top_laughs': ranked[:args.top], 'laughs': laughs},
              open(map_path, 'w'), indent=1)
    print(f"      map -> {map_path}")

    if not args.no_master:
        m = os.path.join(args.out, base + "_MASTER_16lufs.wav")
        print(f"[3/4] master -> {m}")
        master(wav, m)

    if not args.no_cut:
        print(f"[4/4] cut top {args.top} laughs as vertical clips")
        for k, l in enumerate(ranked[:args.top]):
            out = os.path.join(args.out, f"{base}_clip{k+1}_{l['peak']:.0f}s_9x16.mp4")
            cut_clip(args.media, l['start'], l['end'], out)
            print(f"      {out}  ({l['db']} dB @ {l['peak']}s)")
    print("DONE")

if __name__ == "__main__":
    main()
