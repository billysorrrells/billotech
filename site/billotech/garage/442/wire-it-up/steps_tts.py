import sys, soundfile as sf, numpy as np, subprocess, os
sys.path.insert(0,'/home/claude/b442')
from steps import STEPS
from kokoro_onnx import Kokoro
k=Kokoro('kokoro-v1.0.onnx','voices-v1.0.bin')
os.makedirs('steps',exist_ok=True)
for i,(blk,title,disp,narr,imgs,tools,chk) in enumerate(STEPS,1):
    out=f'steps/s{i:02d}.mp3'
    if os.path.exists(out): continue
    s,sr=k.create(narr,voice='am_michael',speed=0.94,lang='en-us')
    s=np.concatenate([np.zeros(int(sr*0.25),dtype=s.dtype),s,np.zeros(int(sr*0.4),dtype=s.dtype)])
    sf.write('tmp.wav',s,sr)
    subprocess.run(['ffmpeg','-y','-loglevel','error','-i','tmp.wav','-ac','1','-codec:a','libmp3lame','-b:a','56k',out],check=True)
    print(i, round(len(s)/sr,1), flush=True)
