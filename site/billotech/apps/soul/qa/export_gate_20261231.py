"""Offline QA gate for exported PCM WAV; FFmpeg reference, not certification."""
import argparse, hashlib, json, math, re, subprocess, wave
from pathlib import Path

def inspect(path, ceiling=-1.0):
    if not math.isfinite(ceiling) or ceiling > 0: raise ValueError('invalid ceiling')
    raw=Path(path).read_bytes()
    with wave.open(str(path),'rb') as w:
        channels, rate, frames, width=w.getnchannels(),w.getframerate(),w.getnframes(),w.getsampwidth()
        if channels not in (1,2) or frames < rate*.4 or width not in (2,3,4): raise ValueError('unsupported PCM fixture')
        if len(w.readframes(frames)) != frames*channels*width: raise ValueError('truncated PCM')
    r=subprocess.run(['ffmpeg','-nostdin','-hide_banner','-i',str(path),'-af','ebur128=peak=true','-f','null','-'],capture_output=True,text=True,check=True,timeout=600)
    s=r.stderr.rsplit('Summary:',1)[1]
    peak=float(re.search(r'Peak:\s+(-?inf|[-+\d.]+)',s).group(1))
    loud=float(re.search(r'I:\s+([-+\d.]+)',s).group(1))
    # Reference prints one decimal; reserve 0.1 dB rather than pass a borderline result.
    passed=peak <= ceiling-.1 and loud > -70
    return dict(sha256=hashlib.sha256(raw).hexdigest(),channels=channels,rate=rate,frames=frames,reference_true_peak_db=None if not math.isfinite(peak) else peak,integrated_lufs=loud,ceiling=ceiling,passed=passed,reference='FFmpeg ebur128; not BS.1770-6 certified')

if __name__=='__main__':
    p=argparse.ArgumentParser();p.add_argument('wav');p.add_argument('--ceiling',type=float,default=-1);a=p.parse_args();r=inspect(a.wav,a.ceiling);print(json.dumps(r,allow_nan=False));raise SystemExit(0 if r['passed'] else 1)
