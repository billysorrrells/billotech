"""Read-only export QC. FFmpeg ebur128 reference adapter, not certification."""
import json, math, re, subprocess, sys

def measure(path):
    p = subprocess.run(['ffmpeg','-nostdin','-hide_banner','-i',str(path),'-map','0:a:0','-af','ebur128=peak=sample+true','-f','null','-'],capture_output=True,text=True,check=True)
    summary=p.stderr.rsplit('Summary:',1)[-1]
    def value(pattern):
        m=re.search(pattern,summary)
        if not m: raise ValueError('Missing meter summary')
        v=float(m.group(1)); return v if math.isfinite(v) else None
    return {'integrated_lufs':value(r'\bI:\s*([-+\d.inf]+)\s*LUFS'), 'sample_peak_dbfs':value(r'Sample peak:\s*Peak:\s*([-+\d.inf]+)\s*dBFS'), 'true_peak_dbtp':value(r'True peak:\s*Peak:\s*([-+\d.inf]+)\s*dBFS'), 'method':'FFmpeg ebur128; summary precision 0.1 dB; not certified'}

if __name__=='__main__':
    print(json.dumps(measure(sys.argv[1]),allow_nan=False))
