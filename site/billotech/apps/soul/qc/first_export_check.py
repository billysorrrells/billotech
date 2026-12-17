"""Run against a staged checkout: python first_export_check.py /path/to/soul."""
import sys, io, wave, struct, math, threading
from pathlib import Path
from http.server import ThreadingHTTPServer, SimpleHTTPRequestHandler
from functools import partial
from playwright.sync_api import sync_playwright

def fixture():
    b=io.BytesIO()
    with wave.open(b,'wb') as w:
        w.setparams((1,2,48000,0,'NONE','not compressed'))
        w.writeframes(b''.join(struct.pack('<h',round(4000*math.sin(2*math.pi*440*i/48000))) for i in range(48000)))
    return b.getvalue()

def validate(data):
    with wave.open(io.BytesIO(data),'rb') as w:
        assert w.getnchannels()==2 and w.getsampwidth()==2
        rate=w.getframerate(); n=w.getnframes(); assert abs(n-rate)<=2, (n,rate)
        x=struct.unpack('<'+'h'*(n*2),w.readframes(n)); assert 100<max(map(abs,x))<32767
        return rate,n

def run(root):
    server=ThreadingHTTPServer(('127.0.0.1',0),partial(SimpleHTTPRequestHandler,directory=str(root)))
    threading.Thread(target=server.serve_forever,daemon=True).start()
    try:
        with sync_playwright() as p:
            b=p.chromium.launch(args=['--no-sandbox'],executable_path='/usr/bin/chromium')
            page=b.new_page(accept_downloads=True); errors=[]; page.on('pageerror',lambda e:errors.append(str(e)))
            page.goto(f'http://127.0.0.1:{server.server_port}/index.html')
            page.locator('#audioFile').set_input_files({'name':'fixture.wav','mimeType':'audio/wav','buffer':fixture()})
            page.locator('#wavExport').wait_for(); page.wait_for_function('!document.querySelector("#wavExport").disabled')
            page.locator('#abBtn').click()
            assert page.locator('#abBtn').get_attribute('aria-pressed')=='true'
            with page.expect_download() as d: page.locator('#wavExport').click()
            assert d.value.suggested_filename.endswith('-dry.wav')
            print('dry WAV',validate(Path(d.value.path()).read_bytes()))
            assert not errors,errors
            b.close()
    finally: server.shutdown(); server.server_close()
if __name__=='__main__': run(Path(sys.argv[1]))
