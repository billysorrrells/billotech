from reportlab.lib.pagesizes import letter
from reportlab.platypus import (BaseDocTemplate, PageTemplate, Frame, Paragraph, Spacer, Image, Table, TableStyle,
                                KeepTogether, PageBreak, Flowable)
from reportlab.lib.styles import ParagraphStyle
from reportlab.lib import colors
from reportlab.lib.units import inch
from reportlab.pdfbase import pdfmetrics
from reportlab.pdfbase.ttfonts import TTFont
from reportlab.graphics.shapes import Drawing, Rect, Line, String, Circle, Polygon, Group
from PIL import Image as PImage
import os

IMG = '/home/claude/b442/img/'
D='/usr/share/fonts/truetype/dejavu/'
pdfmetrics.registerFont(TTFont('Inter', D+'DejaVuSans.ttf'))
pdfmetrics.registerFont(TTFont('InterB', D+'DejaVuSans-Bold.ttf'))
pdfmetrics.registerFont(TTFont('InterBl', D+'DejaVuSansCondensed-Bold.ttf'))
pdfmetrics.registerFont(TTFont('Mono', '/usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf'))

AMBER = colors.HexColor('#f2a93b'); INK = colors.HexColor('#16161a'); DIM = colors.HexColor('#5b5852')
RED = colors.HexColor('#d64545'); GREEN = colors.HexColor('#2f9e5f'); BLUE = colors.HexColor('#2f6fd6'); PAPER = colors.HexColor('#f7f4ee')

body = ParagraphStyle('b', fontName='Inter', fontSize=11.5, leading=16, textColor=INK)
small = ParagraphStyle('s', parent=body, fontSize=9.5, leading=12.5, textColor=DIM)
h1 = ParagraphStyle('h1', fontName='InterBl', fontSize=26, leading=30, textColor=INK, spaceAfter=4)
h2 = ParagraphStyle('h2', fontName='InterBl', fontSize=19, leading=23, textColor=INK, spaceBefore=4, spaceAfter=6)
kick = ParagraphStyle('k', fontName='InterB', fontSize=10, leading=13, textColor=AMBER)
step = ParagraphStyle('st', parent=body, leftIndent=26, firstLineIndent=-26, spaceAfter=6)
cell = ParagraphStyle('c', parent=body, fontSize=9.6, leading=11.8)
cellb = ParagraphStyle('cb', parent=cell, fontName='InterB')

def pimg(name, w, maxh=None):
    path = IMG + name
    iw, ih = PImage.open(path).size
    h = w * ih / iw
    if maxh and h > maxh:
        h = maxh; w = h * iw / ih
    return Image(path, width=w, height=h)

def cap(t): return Paragraph(t, small)

def boxed(flows, color=AMBER, bg=colors.HexColor('#fff8ea'), w=7.0):
    t = Table([[flows]], colWidths=[w * inch])
    t.setStyle(TableStyle([('BOX', (0, 0), (-1, -1), 1.5, color), ('BACKGROUND', (0, 0), (-1, -1), bg),
                           ('LEFTPADDING', (0, 0), (-1, -1), 10), ('RIGHTPADDING', (0, 0), (-1, -1), 10),
                           ('TOPPADDING', (0, 0), (-1, -1), 8), ('BOTTOMPADDING', (0, 0), (-1, -1), 8)]))
    return t

def tools_table(rows):
    data = [[Paragraph('<b>TOOL</b>', cellb), Paragraph('<b>SIZE</b>', cellb), Paragraph('<b>FOR</b>', cellb)]]
    for t, s, u in rows: data.append([Paragraph(t, cell), Paragraph(s, cell), Paragraph(u, cell)])
    tb = Table(data, colWidths=[2.3 * inch, 1.7 * inch, 3.0 * inch], repeatRows=1)
    tb.setStyle(TableStyle([('BACKGROUND', (0, 0), (-1, 0), INK), ('TEXTCOLOR', (0, 0), (-1, 0), colors.white),
                            ('GRID', (0, 0), (-1, -1), 0.4, colors.HexColor('#cfc9be')), ('VALIGN', (0, 0), (-1, -1), 'TOP'),
                            ('ROWBACKGROUNDS', (0, 1), (-1, -1), [colors.white, PAPER])]))
    tb._argW
    # header text white
    for i in range(3): data[0][i] = Paragraph(['TOOL', 'SIZE', 'FOR'][i], ParagraphStyle('hh', parent=cellb, textColor=colors.white))
    tb = Table(data, colWidths=[2.3 * inch, 1.7 * inch, 3.0 * inch], repeatRows=1)
    tb.setStyle(TableStyle([('BACKGROUND', (0, 0), (-1, 0), INK), ('GRID', (0, 0), (-1, -1), 0.4, colors.HexColor('#cfc9be')),
                            ('VALIGN', (0, 0), (-1, -1), 'TOP'), ('ROWBACKGROUNDS', (0, 1), (-1, -1), [colors.white, PAPER])]))
    return tb

def steps(lst, start=1):
    out = []
    for i, s in enumerate(lst, start):
        out.append(Paragraph(f'<font name="InterBl" color="#f2a93b" size="14">{i}</font>&nbsp;&nbsp;&nbsp;{s}', step))
    return out

def section_header(num, title, oneliner):
    return [Paragraph(f'BLOCK {num}', kick), Paragraph(title, h2), Paragraph(oneliner, body), Spacer(1, 8)]

def two(a, b, wa=3.45, wb=3.45):
    t = Table([[a, b]], colWidths=[wa * inch, wb * inch])
    t.setStyle(TableStyle([('VALIGN', (0, 0), (-1, -1), 'TOP'), ('LEFTPADDING', (0, 0), (-1, -1), 0), ('RIGHTPADDING', (0, 0), (-1, -1), 6)]))
    return t

def ref(t): return Paragraph('<font name="InterB" color="#2f6fd6">BOOK:</font> ' + t, small)

def check(lines, w=7.0):
    return boxed([Paragraph('<font name="InterBl">CHECK IT BEFORE YOU MOVE ON</font>', ParagraphStyle('x', parent=body, textColor=GREEN))] +
                 [Paragraph('✔&nbsp; ' + l, body) for l in lines], GREEN, colors.HexColor('#eefaf2'), w)

def warn(lines, w=7.0):
    return boxed([Paragraph('<font name="InterBl">STOP — READ THIS</font>', ParagraphStyle('x', parent=body, textColor=RED))] +
                 [Paragraph('• ' + l, body) for l in lines], RED, colors.HexColor('#fdeeee'), w)

# ---------- drawn diagrams ----------
def fit(d, w):
    k = w / d.width
    d.scale(k, k); d.width *= k; d.height *= k
    return d

def node(d, x, y, w, h, label, fill=colors.white, stroke=INK, fs=10, sub=None):
    d.add(Rect(x, y, w, h, rx=6, ry=6, fillColor=fill, strokeColor=stroke, strokeWidth=1.5))
    d.add(String(x + w / 2, y + h / 2 + (3 if sub else -4), label, fontName='InterB', fontSize=fs, textAnchor='middle', fillColor=INK))
    if sub: d.add(String(x + w / 2, y + h / 2 - 10, sub, fontName='Inter', fontSize=8, textAnchor='middle', fillColor=DIM))

def wire(d, pts, col, w=3, label=None, lp=None):
    for (x1, y1), (x2, y2) in zip(pts, pts[1:]):
        d.add(Line(x1, y1, x2, y2, strokeColor=col, strokeWidth=w))
    if label:
        x, y = lp
        d.add(String(x, y, label, fontName='InterB', fontSize=8.5, fillColor=col))

def diag_battery():
    d = Drawing(500, 250)
    d.add(Rect(0, 0, 500, 250, fillColor=PAPER, strokeColor=None))
    node(d, 20, 150, 120, 60, 'BATTERY', colors.HexColor('#fff3d6'), sub='driver-side front')
    d.add(String(40, 196, '+', fontName='InterBl', fontSize=16, fillColor=RED)); d.add(String(115, 196, '−', fontName='InterBl', fontSize=16, fillColor=INK))
    node(d, 330, 170, 150, 50, 'STARTER SOLENOID', sub='big "BAT" stud')
    node(d, 330, 90, 150, 50, 'HORN RELAY / JCT BLOCK', fs=9, sub='firewall — always hot')
    node(d, 180, 20, 130, 50, 'ENGINE BLOCK', sub='bolt at front, bare metal')
    node(d, 345, 10, 135, 50, 'BODY / FIREWALL', sub='ground strap')
    wire(d, [(40, 210), (40, 235), (300, 235), (300, 195), (330, 195)], RED, 4, 'FAT + CABLE', (150, 239))
    wire(d, [(405, 170), (405, 140)], RED, 2.5, 'red 10-ga + FUSIBLE LINK', (410, 152))
    wire(d, [(115, 150), (115, 45), (180, 45)], INK, 4, '− CABLE to block', (20, 95))
    wire(d, [(310, 35), (345, 35)], INK, 3)
    wire(d, [(95, 150), (95, 120), (160, 120)], INK, 1.5, 'small ground wire → body', (100, 125))
    return d

def diag_relay():
    d = Drawing(500, 270)
    d.add(Rect(0, 0, 500, 270, fillColor=PAPER, strokeColor=None))
    node(d, 10, 200, 135, 50, 'HORN RELAY BIG STUD', fs=8.5, sub='always-hot 12 V')
    node(d, 175, 200, 80, 50, '15 A FUSE', fill=colors.HexColor('#fff3d6'), sub='inline, close to source')
    node(d, 285, 95, 120, 140, 'RELAY', fill=colors.HexColor('#eaeaf2'), fs=12, sub='True Mods EPS134R')
    for lbl, y in [('30', 215), ('86', 185), ('85', 155), ('87', 125), ('87a', 105)]:
        d.add(String(292, y, lbl, fontName='Mono', fontSize=10, fillColor=INK))
    node(d, 10, 120, 135, 50, 'TOGGLE / KEY-ON', fs=9, sub='your ON switch')
    node(d, 10, 40, 135, 50, 'GROUND', sub='clean bare metal')
    node(d, 420, 150, 75, 50, 'HEI CAP', sub='"BAT" spade')
    node(d, 420, 80, 75, 50, 'HOLLEY', fs=9, sub='choke  +')
    node(d, 420, 10, 75, 50, 'TACH', sub='CAPPED')
    wire(d, [(145, 225), (175, 225)], RED, 3, 'red', (150, 230))
    wire(d, [(255, 225), (270, 225), (270, 219), (290, 219)], RED, 3, 'red → 30', (256, 238))
    wire(d, [(145, 145), (220, 145), (220, 189), (290, 189)], colors.HexColor('#7a5af5'), 2, '→ 86', (225, 193))
    wire(d, [(145, 65), (240, 65), (240, 159), (290, 159)], INK, 2, '85 → ground', (165, 70))
    wire(d, [(320, 128), (405, 128), (410, 175), (420, 175)], BLUE, 3.5, 'BLUE 87, 14-ga', (330, 133))
    wire(d, [(410, 128), (410, 105), (420, 105)], BLUE, 2)
    wire(d, [(320, 108), (355, 108)], colors.HexColor('#c9a400'), 2, '87a: cap it', (330, 90))
    d.add(String(357, 30, 'never ground TACH', fontName='InterB', fontSize=8.5, fillColor=RED))
    return d

def diag_cap():
    import math
    d = Drawing(500, 330)
    d.add(Rect(0, 0, 500, 330, fillColor=PAPER, strokeColor=None))
    # engine top view, front at top
    d.add(Rect(150, 40, 200, 250, rx=10, ry=10, fillColor=colors.white, strokeColor=INK, strokeWidth=1.5))
    d.add(String(250, 305, 'FRONT OF CAR ↑ (radiator)', fontName='InterB', fontSize=10, textAnchor='middle', fillColor=INK))
    d.add(String(80, 300, 'DRIVER side', fontName='InterB', fontSize=10, textAnchor='middle', fillColor=BLUE))
    d.add(String(420, 300, 'PASSENGER side', fontName='InterB', fontSize=10, textAnchor='middle', fillColor=BLUE))
    for i, n in enumerate([1, 3, 5, 7]):
        y = 255 - i * 52
        d.add(Circle(120, y, 17, fillColor=colors.HexColor('#fff3d6'), strokeColor=INK))
        d.add(String(120, y - 5, str(n), fontName='InterBl', fontSize=14, textAnchor='middle'))
    for i, n in enumerate([2, 4, 6, 8]):
        y = 255 - i * 52
        d.add(Circle(380, y, 17, fillColor=colors.HexColor('#fff3d6'), strokeColor=INK))
        d.add(String(380, y - 5, str(n), fontName='InterBl', fontSize=14, textAnchor='middle'))
    # distributor at rear center
    cx, cy, R = 250, 70, 42
    d.add(Circle(cx, cy, R, fillColor=colors.HexColor('#f3dada'), strokeColor=RED, strokeWidth=2))
    order = [1, 8, 4, 3, 6, 5, 7, 2]
    start = 60  # degrees: where #1 sits in this example
    for k, n in enumerate(order):
        a = math.radians(start + k * 45)  # counter-clockwise = increasing angle
        x, y = cx + R * math.cos(a), cy + R * math.sin(a)
        d.add(Circle(x, y, 10, fillColor=INK if n == 1 else colors.white, strokeColor=INK))
        d.add(String(x, y - 4, str(n), fontName='InterBl', fontSize=10, textAnchor='middle', fillColor=colors.white if n == 1 else INK))
    d.add(String(cx, cy - 4, 'CCW ↺', fontName='InterBl', fontSize=11, textAnchor='middle', fillColor=RED))
    d.add(String(250, 15, 'HEI at the REAR (firewall). Rotor turns counter-clockwise. #1 = wherever the rotor points at TDC.',
                 fontName='Inter', fontSize=8.5, textAnchor='middle', fillColor=DIM))
    return d

def diag_vacuum():
    d = Drawing(500, 300)
    d.add(Rect(0, 0, 500, 300, fillColor=PAPER, strokeColor=None))
    node(d, 175, 110, 150, 90, 'HOLLEY 0-80457S', fill=colors.HexColor('#eef1f5'), fs=11, sub='on 2→4 adapter plate')
    node(d, 10, 220, 150, 50, 'HEI VACUUM ADVANCE', fs=9, sub='can on distributor')
    node(d, 340, 220, 150, 50, 'PCV VALVE', sub='driver valve cover')
    node(d, 340, 120, 150, 50, 'TRANS MODULATOR', fs=9, sub='automatic only — else CAP')
    node(d, 340, 20, 150, 50, 'VACUUM GAUGE', sub='tee here: 17–21 in. Hg')
    node(d, 10, 120, 150, 50, 'BRAKE BOOSTER', sub='check valve')
    node(d, 10, 20, 150, 50, 'INTAKE ELBOW', fs=9, sub='rear driver corner')
    wire(d, [(200, 200), (200, 245), (160, 245)], GREEN, 3, 'TIMED SPARK port', (165, 250))
    wire(d, [(300, 200), (300, 245), (340, 245)], BLUE, 3, 'BIG base-plate port', (262, 250))
    wire(d, [(325, 150), (340, 150)], colors.HexColor('#7a5af5'), 3, 'front full-manifold', (326, 175))
    wire(d, [(415, 120), (415, 70)], colors.HexColor('#7a5af5'), 2, 'tee', (420, 95))
    wire(d, [(85, 120), (85, 70)], INK, 4, 'metal pipe + short hose', (90, 95))
    d.add(String(250, 85, 'Any nipple left over → CAP IT', fontName='InterB', fontSize=10, textAnchor='middle', fillColor=RED))
    return d

# ---------- page chrome ----------
def on_page(c, doc):
    c.saveState()
    c.setFillColor(INK); c.rect(0, letter[1] - 30, letter[0], 30, fill=1, stroke=0)
    c.setFillColor(AMBER); c.setFont('InterBl', 10); c.drawString(36, letter[1] - 20, 'BILLO GARAGE · 1972 OLDS 442 · WIRE IT UP & FIRE IT')
    c.setFillColor(colors.white); c.setFont('Inter', 9); c.drawRightString(letter[0] - 36, letter[1] - 20, f'page {doc.page}')
    c.setFillColor(DIM); c.setFont('Inter', 7.5)
    c.drawString(36, 20, 'Sources: GM 1972 Olds Assembly Manual 410124 · GM 1972 Olds Wiring Diagrams Sec 12 · GM 1971 Olds Service Manual Sec 6 · Chilton Cutlass RWD 1970-87 · Holley 199R11081')
    c.restoreState()

doc = BaseDocTemplate('/home/claude/b442/442_Wire_It_Up_and_Fire_It.pdf', pagesize=letter, leftMargin=0.75 * inch, rightMargin=0.75 * inch,
                      topMargin=0.7 * inch, bottomMargin=0.6 * inch, title='1972 Olds 442 — Wire It Up & Fire It', author='Billo Garage')
doc.addPageTemplates([PageTemplate(id='p', frames=[Frame(doc.leftMargin, doc.bottomMargin, doc.width, doc.height, id='f')], onPage=on_page)])
S = []

# ---------- COVER ----------
S += [Spacer(1, 6), Paragraph('1972 OLDS 442', kick), Paragraph('Wire It Up & Fire It', h1),
      Paragraph('Battery → grounds → HEI power & fuse → spark plug wires → vacuum hoses → first start & timing. '
                'One block at a time. Every block shows you the picture first, then tells you what to do, what tool and what size.', body),
      Spacer(1, 8), pimg('photo_bay_map.jpg', 4.6 * inch, 5.6 * inch), cap('Your bay (Dec 11). Use this photo to find everything the steps talk about.'), Spacer(1, 6)]
S.append(boxed([Paragraph('<b>YOUR CAR:</b> VIN 3F87H2M242574 · Olds 350 Rocket V8 (Olds-built, not a Chevy) · HEI distributor at the REAR · '
                          'Holley 0-80457S 4-barrel (electric choke) on a 2→4 adapter · mechanical fuel pump (stock) · push-start button.', body)]))
S.append(PageBreak())

# ---------- SAFETY + ORDER ----------
S += [Paragraph('READ FIRST', kick), Paragraph('The order matters', h2)]
S.append(warn(['Battery stays <b>disconnected</b> until Block 1 says hook it up. Negative cable goes on <b>last</b>, comes off <b>first</b>.',
               'This car has had <b>two fires</b>. Keep a fire extinguisher (ABC) within arm\'s reach the whole time.',
               'Pull the <b>dry leaves</b> out of the cowl (bottom of the windshield) before you crank. They sit next to hot parts.',
               'Crank only in <b>Park or Neutral</b>. Your neutral-safety switch is bypassed, so the button will crank it in gear.',
               'Never ground the <b>TACH</b> terminal on the HEI cap. It burns the module and coil.']))
S += [Spacer(1, 10), Paragraph('<b>The 7 blocks, in order:</b>', body)]
S += steps(['Battery & grounds (the foundation — bad grounds cause half of all "no start")',
            'Kill the wire-nut splice (fire risk)',
            'HEI power: the fuse, the relay and the BAT wire',
            'Find #1, set the distributor, run the spark plug wires',
            'Vacuum hoses: every port, where it goes',
            'Fuel & choke quick check, air cleaner on',
            'First start and set the timing'])
S.append(PageBreak())

# ---------- TOOLS ----------
S += [Paragraph('GET THESE BEFORE YOU START', kick), Paragraph('Tools & sizes', h2),
      Paragraph('Sizes marked <b>(check fit)</b> are the normal GM size for this part, but your books do not print the size — test the tool on the bolt before you lean on it.', small), Spacer(1, 6)]
S.append(tools_table([
    ('3/8-in. drive ratchet, 6-in. extension, swivel', '—', 'Everything below'),
    ('Wrench / socket', '1/2 in. (13 mm) (check fit)', 'Battery top-post clamp bolts'),
    ('Battery terminal brush', 'post + clamp type', 'Shiny-clean posts and clamps'),
    ('Socket', '9/16 in. (check fit)', 'Starter solenoid big BAT stud nut'),
    ('Socket / nut driver', '3/8 in. (check fit)', 'Solenoid small "S" terminal nut'),
    ('Socket', '1/2 and 9/16 in. (check fit)', 'Ground cable bolt on the block, ground strap'),
    ('Spark plug socket (rubber insert)', '13/16 in. — if the plug hex is smaller it is 5/8 in.', 'Spark plugs (AC R46S)'),
    ('Torque wrench (ft-lb)', '35 ft-lb', 'Spark plugs (GM spec)'),
    ('Inch-pound torque driver', '48 and 60 in-lb', 'HEI module and coil-cover screws'),
    ('Wire-type gap gauge', '.040 in.', 'Spark plug gap'),
    ('Distributor wrench or socket', '9/16 in. (check fit)', 'Distributor hold-down clamp bolt'),
    ('Breaker bar + socket on front crank bolt', 'fit to your bolt', 'Turning the engine by hand to find #1'),
    ('Screwdrivers', '#2 Phillips, small flat', 'HEI cap screws, hose clamps'),
    ('Nut driver', '5/16 in. (check fit)', 'Worm-gear hose clamps'),
    ('Digital multimeter + 12 V test light', '—', 'Voltage checks every block'),
    ('Inductive timing light', '—', 'Setting timing (Block 7)'),
    ('Vacuum gauge + hand vacuum pump', '0–30 in. Hg', 'Vacuum checks (Block 5)'),
    ('Ratcheting crimper, heat gun', 'red / blue / yellow terminals', 'Wire-nut fix, relay wiring'),
    ('Heat-shrink butt connectors', 'blue = 16–14 ga, yellow = 12–10 ga', 'Splices — never wire nuts'),
    ('Inline fuse holder + fuse', '15 A (ATC/ATO blade)', 'HEI feed'),
    ('Vacuum caps assortment, vacuum hose, PCV hose', 'match each nipple', 'Block 5'),
    ('Dielectric grease, zip ties, split loom, paint marker', '—', 'Boots, routing, marking #1'),
    ('ABC fire extinguisher', '—', 'Always')]))
S.append(PageBreak())

# ---------- BLOCK 1 ----------
S += section_header(1, 'Battery & grounds', 'Electricity has to get out of the battery AND back to it. The fat red cable feeds the starter; the black cables bring it home through the engine and the body. Do the grounds right and half your problems never show up.')
S.append(two([pimg('gm_fig12_16_battery.jpg', 3.4 * inch), cap('GM Wiring Diagrams Fig. 12-16 — battery cable routing, A-body (your Cutlass).')],
             [fit(diag_battery(), 3.35 * inch), cap('Simple map: where each cable goes.')], 3.45, 3.45))
S.append(Spacer(1, 4))
S += steps(['Key out. Toggle OFF. Both battery cables OFF the battery.',
            'Scrub both battery posts and both clamps with the terminal brush until they are shiny. Dull gray = resistance.',
            '<b>Negative cable to the engine:</b> follow the black − cable to the bolt on the front of the block (GM part 9428638 bolt with lock washer). Take it off, clean the cable eye and the block spot to bare metal, bolt it back tight. GM says install the cable eye at the <b>3 o\'clock</b> position.',
            '<b>Engine-to-body strap:</b> find the braided ground strap between the engine and the body/firewall. Clean both ends to bare metal and tighten.',
            '<b>Small ground wire:</b> the thin wire off the battery − cable goes to the body near the battery. Clean and tighten.',
            '<b>Positive cable:</b> the fat red + cable runs from the battery to the <b>big "BAT" stud on the starter solenoid</b>. Route it the factory way (next page) and keep it off the headers and the brake booster.',
            'At the solenoid big stud you will also see the <b>red 10-gauge wire with the fusible link</b>. That wire feeds the horn relay / junction block on the firewall, which feeds the whole car. Leave it on the big stud.'])
S.append(PageBreak())
S += [Paragraph('BLOCK 1 · continued', kick), Paragraph('Route the + cable like the factory did', h2)]
S.append(two([pimg('gm_pos_cable_valvecover.jpg', 2.5 * inch), cap('GM Assembly Manual sec. 6-1 p. 111 — + cable clipped to the LH (driver) valve cover with strap 409217 (stick-shift routing).')],
             [pimg('gm_neg_cable.jpg', 4.1 * inch), cap('GM Assembly Manual sec. 6-1 p. 112 — − cable to the engine, bolt 9428638, cable at 3 o\'clock.'),
              Spacer(1, 6), pimg('photo_battery.jpg', 2.6 * inch, 3.3 * inch), cap('Your battery corner — top-post clamps.')], 2.6, 4.3))
S += steps(['<b>Automatic car:</b> the + cable runs along the frame and through the "filler plate" clip and the clamp tube (Fig. 12-16 "A.M.T."). <b>Stick car:</b> it runs along the driver valve cover through the straps (p. 111). Use whichever route your car has — the clips will still be there.',
            '<b>Before the − cable goes on:</b> look at the relay. The <b>yellow 87a</b> wire must be capped and touching nothing. The old <b>pink</b> and <b>yellow</b> coil wires must be taped off. (A live 87a touching the old crank wire is one way your fuse got blown.)',
            'Put the <b>+ clamp on first</b>, tighten it until you cannot twist it by hand. Then the <b>− clamp last</b>.'], 8)
S.append(check(['Meter across the battery posts: <b>12.4 – 12.7 V</b>.',
                'Cranking later: meter from battery − post to the engine block should read <b>under 0.3 V</b>. More than that = clean that ground again.']))
S.append(ref('GM 1972 Olds Wiring Diagrams Fig. 12-15, 12-16 · GM 1972 Assembly Manual 410124 sec. 6-1 pp. 111, 112, 115 (ground strap) · Chilton 6-31 (fusible links).'))
S.append(PageBreak())

# ---------- BLOCK 2 ----------
S += section_header(2, 'Kill the wire-nut splice', 'There is a wire nut on a 12-volt red wire by the booster. Wire nuts are for house wiring. In a car they shake loose, arc and start fires. It was flagged in June and it is still there.')
S.append(two([pimg('photo_forensic_map.jpg', 3.4 * inch), cap('Your June 29 map — the wire nut is the red box, right side.')],
             [Spacer(1, 4)] + steps(['Battery − cable OFF.',
                                     'Cut the wire nut off. Strip 3/8 in. of bare copper on each wire end.',
                                     'Match the connector to the wire: <b>blue</b> for 16–14 gauge, <b>yellow</b> for 12–10 gauge.',
                                     'Crimp with the ratcheting crimper until it clicks. Tug each wire hard — it should not move.',
                                     'Heat-shrink with the heat gun until it seals.',
                                     'While you are there: the loose <b>red loop</b> over the booster goes into split loom, zip-tied every 6–8 inches, away from the booster and exhaust.']), 3.45, 3.45))
S.append(check(['Tug test passes on both sides.', 'No bare copper showing anywhere.']))
S.append(PageBreak())

# ---------- BLOCK 3 ----------
S += section_header(3, 'HEI power: the fuse, the relay, the BAT wire', 'Your HEI needs a full 12 volts on its "BAT" spade with the key on — not the old pink resistor wire (that only gives about 8 V). A relay does the heavy lifting; the 15-amp fuse protects it.')
S.append(two([fit(diag_relay(), 4.3 * inch), cap('How the HEI power is supposed to be wired on your car.')],
             [pimg('photo_blue87_bat.jpg', 2.5 * inch, 3.3 * inch), cap('Your car: BLUE 87 lands on the cap\'s BAT spade. TACH stays capped.')], 4.4, 2.6))
S += steps(['<b>Pin 30</b> (red): from the <b>horn relay big stud</b> (always-hot 12 V) → through the <b>15 A inline fuse</b> → to relay pin 30. Put the fuse holder close to the horn relay.',
            '<b>Pin 86</b>: from your <b>toggle / key-on switch</b>. This is the "turn on" signal.',
            '<b>Pin 85</b>: to a <b>clean ground</b> (bare metal, star washer).',
            '<b>Pin 87</b> (blue, 14-gauge): to the <b>BAT</b> spade on the HEI cap. Read the letters molded in the cap — BAT is the one you want.',
            'Also from <b>87</b>: the Holley choke <b>+</b> wire. Choke <b>−</b> terminal goes to ground. (Holley says the choke needs a switched 12 V from a relay — never from the coil.)',
            '<b>87a</b> (yellow): <b>cap it</b>. Nothing connects to it.',
            '<b>TACH</b> spade on the cap: leave it <b>capped</b>. Never ground it.',
            'The push-start button wire goes to the <b>small "S" terminal on the solenoid</b> — a different circuit. If the relay blue wire goes to the solenoid instead of the cap, fix it: blue 87 = cap BAT only.'])
S.append(two([pimg('photo_cap_terminals.jpg', 2.4 * inch, 2.8 * inch), cap('New black cap: BAT and TACH spades under the coil.')],
             [pimg('photo_relay.jpg', 3.0 * inch, 2.3 * inch), cap('Your relay — True Mods EPS134R, pins 30/85/86/87/87a printed on the side.'),
              check(['Switch OFF: <b>0 V</b> at cap BAT.', 'Switch ON: about <b>12.4 V</b> at cap BAT.', 'While cranking: <b>above 9.5 V</b> at cap BAT.'], 4.25)], 2.6, 4.4))
S.append(ref('Chilton Cutlass p. 2-19 (no-spark check at BAT), p. 2-24 (BAT voltage, never ground TACH) · GM 1971 Sec 6 p. 6C-4 (old switch grounds ignition with key OFF) · Holley 199R11081 p. 5 (electric choke 12 V).'))
S.append(PageBreak())

# ---------- BLOCK 4 ----------
S += section_header(4, 'Find #1, set the distributor, run the plug wires', 'Firing order 1-8-4-3-6-5-7-2. The distributor sits at the back of the engine and spins counter-clockwise. Driver side is cylinders 1-3-5-7 front to back; passenger side is 2-4-6-8.')
S.append(two([pimg('chilton_fig13_firing.jpg', 3.2 * inch), cap('Chilton p. 2-13, Fig. 13 — 1970-74 Olds-built 350/455: 1-8-4-3-6-5-7-2, counter-clockwise.')],
             [fit(diag_cap(), 3.5 * inch), cap('Same thing, drawn from above with the front of the car at the top.')], 3.3, 3.6))
S += steps(['<b>Cap check first:</b> pop the cap. If it is scorched or has black carbon lines inside (your old red cap was), put on the <b>new black cap + Proform C834 coil + the RFI ground strap</b>. Coil-cover screws <b>60 in-lb</b>.',
            'Pull the <b>#1 plug</b> (driver side, front). Put your thumb over the hole.',
            'Turn the engine <b>clockwise</b> (from the front) with the breaker bar on the front crank bolt. When air pushes your thumb, slow down and line the pulley notch up on <b>0</b> on the timing scale. That is #1 top-dead-center.',
            'Look at the rotor. The tower it points at is <b>#1</b>. Mark it on the cap with the paint marker.',
            '<b>If the distributor is out:</b> drop it in with the rotor on #1. It will sit about <b>1/4 in. high</b> until the gear catches the oil-pump drive. Do <b>not</b> pull it down with the bolt — turn the crank a little until it drops. Then snug the hold-down clamp.',
            'Gap each new plug (AC <b>R46S</b>) to <b>.040 in.</b>. Thread in by hand, then torque to <b>35 ft-lb</b>.',
            'Wires <b>one at a time</b>: #1 tower → #1 plug. Then go <b>counter-clockwise</b> around the cap: next tower = 8, then 4, 3, 6, 5, 7, 2.',
            'Dab dielectric grease in every boot. Push until it clicks. Use the wire separators/brackets, keep every wire off the exhaust manifolds.'])
S.append(two([pimg('photo_rfi_strap.jpg', 2.4 * inch, 1.9 * inch), cap('RFI ground strap — goes back on with the coil.')],
             [check(['Wire resistance (Chilton 2-20): under 15 in. = 3-10 k ohm · 15-25 in. = 4-15 k · 25-35 in. = 6-20 k · over 35 in. = 25 k max.',
                     'HEI module screws 48 in-lb with silicone grease under the module.'], 4.25)], 2.6, 4.4))
S.append(ref('Chilton Cutlass pp. 2-13 (Fig. 13), 2-16, 2-18 (Fig. 27), 2-20, 2-22/23, 2-24, 2-25 · GM 1971 Sec 6 pp. 6B-2/3, 6C-1/2 · Chilton p. 2-3 tune-up chart (R46S, .040).'))
S.append(PageBreak())

# ---------- BLOCK 5 ----------
S += section_header(5, 'Vacuum hoses: every port, where it goes', 'Vacuum is the engine sucking air. Some parts need it all the time (brakes, PCV); the distributor only wants it when you open the throttle. Any open nipple is a vacuum leak — cap it.')
S.append(two([pimg('holley_fig2a.jpg', 3.4 * inch), cap('Holley manual Fig. 2a — TIMED SPARK port is on the choke side of the primary metering block → distributor vacuum advance.')],
             [pimg('holley_fig3.jpg', 2.7 * inch), cap('Holley Fig. 3 — big base-plate port = full manifold vacuum (power brake or PCV); small ones are full manifold too.')], 3.5, 3.4))
S.append(fit(diag_vacuum(), 6.6 * inch))
hose = [[Paragraph(h, ParagraphStyle('hh', parent=cellb, textColor=colors.white)) for h in ('FROM', 'TO', 'WHY / CHECK')]]
for a, b, c in [
    ('Holley <b>TIMED SPARK</b> port (choke side, primary metering block)', 'HEI <b>vacuum advance can</b>', 'Hand pump ~15 in. Hg: it holds and the timing mark moves.'),
    ('Holley <b>big base-plate</b> port (Fig. 3)', '<b>PCV valve</b> in the driver valve cover', 'Shake the PCV valve — it must rattle.'),
    ('<b>Intake elbow</b>, rear driver corner (factory)', 'Metal pipe along driver valve cover → short hose → <b>booster check valve</b>', 'Factory route. Holley also allows its power-brake fitting.'),
    ('Holley <b>front full-manifold</b> port', '<b>Transmission modulator</b> if automatic', 'Stick shift: cap it.'),
    ('Same front port (tee)', '<b>Vacuum gauge</b> while tuning', '17–21 in. Hg steady at idle.'),
    ('<b>Breather</b>, passenger valve cover', 'Fresh air (filter) — no hose to carb needed', 'PCV goes in the OPPOSITE cover from the breather.'),
    ('Every other nipple', '<b>CAP</b>', 'Including the 2→4 adapter plate ports you do not use.')]:
    hose.append([Paragraph(a, cell), Paragraph(b, cell), Paragraph(c, cell)])
ht = Table(hose, colWidths=[2.45 * inch, 2.35 * inch, 2.2 * inch])
ht.setStyle(TableStyle([('BACKGROUND', (0, 0), (-1, 0), INK), ('GRID', (0, 0), (-1, -1), 0.4, colors.HexColor('#cfc9be')),
                        ('VALIGN', (0, 0), (-1, -1), 'TOP'), ('ROWBACKGROUNDS', (0, 1), (-1, -1), [colors.white, PAPER])]))
S += [PageBreak(), Paragraph('BLOCK 5 · continued', kick), Paragraph('The hose list', h2), ht, Spacer(1, 8)]
S.append(two([pimg('gm_dist_vac_hose.jpg', 2.9 * inch), cap('GM Assembly p. 115 Fig. 3 — the factory ran the distributor vacuum hose in the strap on the valve cover with the harness. Do the same.')],
             [warn(['Your intake is a <b>2-barrel</b> manifold with a <b>2→4 adapter</b> under the Holley. Before the hoses go on, photograph the adapter plate and find which of its ports are live. Cap every one you do not use.',
                    'The old factory distributor vacuum switch / solenoid hoses (Assembly p. 134) are for the stock carb. Do not reconnect them to the Holley.'], 3.85)], 3.0, 4.0))
S.append(ref('Holley 199R11081 pp. 4-5 (steps 6-8, Fig. 2a, Fig. 3) · GM 1972 Assembly 410124 sec. 5 p. 114, sec. 6-1 pp. 87, 115, 134 · Chilton pp. 1-12 (PCV), 2-22 (vacuum advance test).'))
S.append(PageBreak())

# ---------- BLOCK 6 ----------
S += section_header(6, 'Fuel & choke quick check, air cleaner on', 'You kept the stock mechanical pump. Fuel goes one way: tank → pump → filter → gauge → carb.')
S += steps(['Trace the fuel: <b>tank 3/8-in. line → pump IN</b>, <b>pump OUT → filter → pressure gauge → Holley inlet</b>. Every clamp tight, no cracked rubber.',
            'Leave the chrome regulator <b>out of the line</b> unless the gauge reads <b>over 7 psi</b>.',
            'Choke wire on: <b>+</b> from relay 87 (Block 3), <b>−</b> to ground.',
            'Put an <b>air cleaner on the Holley</b> before you start it. Check the throttle opens all the way without hitting it.'])
S.append(check(['No fuel smell, no drips at any fitting.', 'With the switch ON, choke plate slowly opens over a few minutes.']))
S.append(ref('Holley 199R11081 pp. 5-7 · GM 1971 Sec 6 pp. 6B-39..41 (fuel pump) · Holley 199R7463-2 (fuel supply).'))
S.append(Spacer(1, 14))

# ---------- BLOCK 7 ----------
S += section_header(7, 'First start and set the timing', 'Fire extinguisher in reach. Transmission in Park or Neutral.')
S += steps(['Switch ON. Re-check <b>~12.4 V</b> at the cap BAT spade.',
            'Crank in short bursts — <b>10 seconds max</b>, then rest 30 seconds. Watch for leaks and smoke.',
            'Once it runs, let it warm up. Shut it off.',
            'Clip the <b>inductive timing light on the #1 wire</b> (driver front). Do not pierce the wire.',
            'Pull the <b>vacuum advance hose</b> off the distributor and <b>plug it</b>.',
            'Start it, set idle to spec. Aim the light at the pulley notch.',
            'Loosen the hold-down clamp. Turn the distributor body: <b>clockwise = more advance</b>, <b>counter-clockwise = less</b>. Set the notch on <b>8° before top-dead-center</b> (factory). Your notes target 10–12° with HEI — start at 8, test-drive, then move up 2° at a time; back off 2° if it pings.',
            'Tighten the clamp, re-check, put the vacuum hose back. Read your vacuum gauge: <b>17–21 in. Hg steady</b>.',
            'Holley tune last: float level each bowl, idle mixture by vacuum, then curb idle (Holley pp. 9-10).'])
S.append(pimg('chilton_2-25_strip.jpg', 6.2 * inch, 4.2 * inch) if os.path.exists(IMG + 'chilton_2-25_strip.jpg') else Spacer(1, 1))
S.append(ref('Chilton Cutlass pp. 2-3 (8° BTDC, R46S .040), 2-24, 2-25 steps 1-9 · GM 1971 Sec 6 p. 6C-3 (each indicator slot = 4°).'))
S.append(Spacer(1, 10))
S.append(boxed([Paragraph('<font name="InterBl">STILL OPEN — the books can\'t answer these, only your eyes can</font>', body)] +
               [Paragraph('• ' + t, body) for t in [
                   'Automatic or stick? (decides the + cable route, the modulator hose, idle speed and 6° vs 8° timing).',
                   'Which 2→4 adapter ports are live (photograph it with the carb off).',
                   'Where the relay BLUE 87 really ends — cap BAT (correct) or solenoid S (wrong).',
                   'The fuse size actually in the holder (should be 15 A for the HEI feed).']], BLUE, colors.HexColor('#eef3fd')))
doc.build(S)
print('built')
