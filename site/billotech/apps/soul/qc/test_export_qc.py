import tempfile, subprocess, pathlib, unittest
from export_qc import measure
class QC(unittest.TestCase):
    def fixture(self, expr, layout='mono'):
        with tempfile.TemporaryDirectory() as d:
            p=pathlib.Path(d)/'test.wav'
            subprocess.run(['ffmpeg','-v','error','-f','lavfi','-i',f'aevalsrc={expr}:s=48000:d=3:c={layout}','-c:a','pcm_f32le',str(p)],check=True)
            return measure(p)
    def test_inter_sample(self):
        a=self.fixture('0.8*sin(2*PI*12000*t+PI/4)'); self.assertGreater(a['true_peak_dbtp']-a['sample_peak_dbfs'],2)
    def test_stereo(self):
        s='0.1*sin(2*PI*997*t)'; a=self.fixture(s); b=self.fixture(s+'|'+s,'stereo'); self.assertAlmostEqual(b['integrated_lufs']-a['integrated_lufs'],3,delta=.2)
    def test_lfe(self):
        s='0.1*sin(2*PI*997*t)'; a=self.fixture(s+'|0|0|0|0|0','5.1'); b=self.fixture(s+'|0|0|0.8*sin(2*PI*60*t)|0|0','5.1'); self.assertEqual(a['integrated_lufs'],b['integrated_lufs']); self.assertGreater(b['true_peak_dbtp'],a['true_peak_dbtp'])
    def test_surround(self):
        s='0.1*sin(2*PI*997*t)'; a=self.fixture(s+'|0|0|0|0|0','5.1'); b=self.fixture('0|0|0|0|'+s+'|0','5.1'); self.assertAlmostEqual(b['integrated_lufs']-a['integrated_lufs'],1.5,delta=.2)
if __name__=='__main__': unittest.main()
