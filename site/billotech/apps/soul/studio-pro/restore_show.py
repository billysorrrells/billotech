#!/usr/bin/env python3
"""Local streaming show restoration. Requires FFmpeg/ffprobe; does not upload files.
Use only authorized recordings. No automatic separation or synthetic audience.
"""
import argparse, json, math, pathlib, re, subprocess, tempfile, os, hashlib

def run(cmd):
    p=subprocess.run(cmd,stdout=subprocess.PIPE,stderr=subprocess.PIPE,text=True,check=False)
    if p.returncode: raise RuntimeError(p.stderr[-2000:])
    return p.stderr

def inspect(path):
    p=subprocess.run(['ffprobe','-v','error','-select_streams','a:0','-show_entries','stream=duration,channels,sample_rate:format=duration','-of','json',str(path)],capture_output=True,text=True,check=True)
    x=json.loads(p.stdout); s=x['streams'][0]; d=float(s.get('duration') or x['format']['duration']);
    if not math.isfinite(d) or d<=0: raise ValueError('Unknown input duration')
    return d

def analyze(path,target,tp):
    log=run(['ffmpeg','-hide_banner','-nostats','-i',str(path),'-vn','-af',f'loudnorm=I={target}:TP={tp}:LRA=11:print_format=json','-f','null','-'])
    for block in reversed(re.findall(r'\{[^{}]+\}',log)):
        try:
            d=json.loads(block)
            if 'input_i' in d:return d
        except ValueError: pass
    raise RuntimeError('No FFmpeg loudness receipt')

def main():
    p=argparse.ArgumentParser(description=__doc__);p.add_argument('voice',type=pathlib.Path);p.add_argument('output',type=pathlib.Path);p.add_argument('--room',type=pathlib.Path);p.add_argument('--offset-ms',type=float,default=0);p.add_argument('--room-db',type=float,default=-8);p.add_argument('--voice-db',type=float,default=0);p.add_argument('--hum',type=int,choices=[0,50,60],default=0);p.add_argument('--harmonics',type=int,choices=range(1,5),default=2);p.add_argument('--highpass',type=float,default=70);p.add_argument('--target-lufs',type=float,default=-16);p.add_argument('--true-peak',type=float,default=-2);a=p.parse_args()
    for value,lo,hi in [(a.offset_ms,-10000,10000),(a.room_db,-36,18),(a.voice_db,-36,18),(a.highpass,0,180),(a.target_lufs,-30,-10),(a.true_peak,-9,-1)]:
        if not math.isfinite(value) or not lo<=value<=hi:p.error('Parameter outside supported range')
    if a.output.suffix.lower()!='.wav':p.error('Output must be .wav')
    receipt=a.output.with_suffix('.receipt.json')
    if a.output.exists() or receipt.exists():p.error('Output or receipt already exists; choose a new path')
    d=inspect(a.voice);a.output.parent.mkdir(parents=True,exist_ok=True)
    voice=['aresample=48000','aformat=channel_layouts=stereo'];
    if a.highpass:voice.append(f'highpass=f={a.highpass}')
    if a.hum:voice.extend(f'bandreject=f={a.hum*h}:width_type=q:width=35' for h in range(1,a.harmonics+1))
    voice.extend(['acompressor=threshold=0.1:ratio=2:attack=8:release=150',f'volume={a.voice_db}dB'])
    args=['ffmpeg','-hide_banner','-nostats','-n','-i',str(a.voice)]
    if a.room:
        inspect(a.room);args+=['-i',str(a.room)];room=['aresample=48000','aformat=channel_layouts=stereo'];
        if a.offset_ms>0:room.append(f'adelay={round(a.offset_ms*48)}S:all=1')
        if a.offset_ms<0:room+= [f'atrim=start_sample={round(-a.offset_ms*48)}','asetpts=PTS-STARTPTS']
        room.append(f'volume={a.room_db}dB');graph='[0:a:0]'+','.join(voice)+'[v];[1:a:0]'+','.join(room)+'[r];[v][r]amix=inputs=2:duration=first:normalize=0[m]'
    else:graph='[0:a:0]'+','.join(voice)+'[m]'
    with tempfile.TemporaryDirectory(dir=a.output.parent,prefix='.billo-') as temp:
        mid=pathlib.Path(temp)/'premaster.wav';final=pathlib.Path(temp)/'final.wav';run(args+['-filter_complex',graph,'-map','[m]','-t',f'{d:.9f}','-c:a','pcm_f32le','-rf64','auto',str(mid)])
        first=analyze(mid,a.target_lufs,a.true_peak);keys=['input_i','input_tp','input_lra','input_thresh','target_offset'];v=[float(first[k]) for k in keys]
        if not all(math.isfinite(i) for i in v):raise RuntimeError('Cannot master silent/invalid input')
        filt=f'loudnorm=I={a.target_lufs}:TP={a.true_peak}:LRA=11:measured_I={v[0]}:measured_TP={v[1]}:measured_LRA={v[2]}:measured_thresh={v[3]}:offset={v[4]}:linear=true:print_format=json'
        run(['ffmpeg','-hide_banner','-nostats','-n','-i',str(mid),'-af',filt,'-ar','48000','-c:a','pcm_s24le','-rf64','auto',str(final)])
        post=analyze(final,a.target_lufs,a.true_peak);tp=float(post['input_tp']); loud=float(post['input_i']);ok=math.isfinite(tp) and tp<=a.true_peak+.2 and math.isfinite(loud) and abs(loud-a.target_lufs)<=1
        h=hashlib.sha256();
        with final.open('rb') as f:
            for block in iter(lambda:f.read(1024*1024),b''):h.update(block)
        report={'schema':1,'mode':'same-show restoration','voice':str(a.voice),'room':str(a.room) if a.room else None,'settings':{k:str(v) if isinstance(v,pathlib.Path) else v for k,v in vars(a).items()},'duration_seconds':d,'premaster':first,'final_measured':post,'quality_gate_passed':ok,'sha256':h.hexdigest(),'note':'FFmpeg loudnorm measurement, not independent certified compliance. Review by listening. No generated audience.'}
        if not ok:raise RuntimeError('Master failed target tolerance: '+json.dumps(report))
        # Exclusive destination creation, avoiding overwrite even if another process races.
        with final.open('rb') as src,a.output.open('xb') as dst:
            import shutil;shutil.copyfileobj(src,dst,1024*1024)
        with receipt.open('x') as f:json.dump(report,f,indent=2)
        print(json.dumps({'output':str(a.output),'receipt':str(receipt),'measured_lufs':loud,'measured_true_peak_dbtp':tp,'duration_seconds':d,'passed':ok}))
if __name__=='__main__':main()
