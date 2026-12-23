# Dessine les images de l'installateur (assets/*.bmp) pour les échelles Windows de 100 à 200 %.
# Coordonnées logiques : fenêtre de 960 x 512 à 100 %. Tout est dessiné en 4x puis réduit.
import os, sys
from PIL import Image, ImageDraw, ImageFont, ImageFilter

K = 4
W, H, LW = 960, 512, 396                      # fenêtre et largeur du panneau gauche
BLUE, WHITE, GREY = (46, 150, 255), (245, 245, 245), (170, 170, 172)
BG, CARD, LINE = (19, 19, 20), (25, 25, 26), (52, 52, 54)
INTER = '/usr/share/fonts/opentype/inter/Inter-%s.otf'
OUT = 'assets'

def font(style, size): return ImageFont.truetype(INTER % style, int(round(size * K)))
def p(*v): return [int(round(a * K)) for a in v]

def text(d, x, y, s, style='Regular', size=14, color=WHITE, anchor='ls'):
    d.text(tuple(p(x, y)), s, font=font(style, size), fill=color, anchor=anchor)

def width(s, style, size): return font(style, size).getlength(s) / K

def box(d, x0, y0, x1, y1, r, fill=None, outline=None, w=1.0):
    d.rounded_rectangle(p(x0, y0, x1, y1), int(r * K), fill=fill, outline=outline, width=int(round(w * K)) if outline else 0)

def line(d, pts, color, w):
    q = [tuple(p(*a)) for a in pts]
    d.line(q, fill=color, width=int(w * K), joint='curve')
    for x, y in (q[0], q[-1]):
        r = w * K / 2
        d.ellipse([x - r, y - r, x + r, y + r], fill=color)

def glow(img, shape, color, blur):
    layer = Image.new('RGBA', img.size, (0, 0, 0, 0))
    shape(ImageDraw.Draw(layer), color)
    layer = layer.filter(ImageFilter.GaussianBlur(blur * K))
    img.alpha_composite(layer)

def app_icon(side):
    ico = Image.open('../g3control/icon.ico')
    ico.size = max(ico.info['sizes'])
    return ico.convert('RGBA').resize((side * K, side * K), Image.LANCZOS)

# ---------------------------------------------------------------- panneau gauche
def left_panel():
    img = Image.new('RGBA', (LW * K, H * K), (11, 11, 12, 255))
    glow(img, lambda d, c: d.ellipse(p(-90, 250, 470, 470), fill=c), (0, 120, 255, 60), 40)
    d = ImageDraw.Draw(img)
    d.polygon([tuple(p(*a)) for a in ((300, 0), (LW, 0), (LW, 90), (170, H), (120, H))], fill=(17, 17, 18, 255))
    glow(img, lambda g, c: g.line(p(-20, 160, 130, 262), fill=c, width=6 * K), (0, 130, 255, 130), 4)
    d = ImageDraw.Draw(img)
    line(d, [(-20, 160), (60, 214)], (0, 104, 205), 1.2)

    # nom du logiciel avec sa propre icône
    name_w = width('G3 Control', 'ExtraBold', 38)
    x = (LW - (52 + 12 + name_w)) / 2
    img.alpha_composite(app_icon(52), tuple(p(x, 26)))
    d = ImageDraw.Draw(img)
    text(d, x + 64, 60, 'G3 Control', 'ExtraBold', 38, BLUE)
    text(d, x + 66, 78, 'POUR TABLE MAONO G3', 'SemiBold', 11.5, WHITE)

    # accroche
    text(d, LW / 2 - 4, 128, 'Prenez le contrôle', 'Italic', 25, WHITE, 'ms')
    a, b = 'de votre ', 'son'
    wa, wb = width(a, 'Italic', 25), width(b, 'BoldItalic', 26)
    x = (LW - wa - wb) / 2 + 2
    text(d, x, 156, a, 'Italic', 25, WHITE)
    text(d, x + wa, 156, b, 'BoldItalic', 26, BLUE)
    line(d, [(x + wa - 8, 169), (x + wa + 22, 164), (x + wa + 62, 163.5)], BLUE, 2.2)

    # la table : découpe de l'image de référence, bords fondus
    ref = Image.open('reference.png').convert('RGB').crop((18, 362, 668, 742))
    # le halo jaune passe en bleu, sauf le logo et le pad jaune de la table
    hu, sa, va = ref.convert('HSV').split()
    jaune = hu.point(lambda x: 255 if 12 <= x <= 52 else 0)
    d0 = ImageDraw.Draw(jaune)
    for x0, y0, x1, y1 in ((138, 416, 272, 458), (524, 446, 614, 520)):      # repères sur le rendu 2x
        f = lambda v, o: int((v / 2 - o) * ref.width / 370)
        d0.rectangle((f(x0, 13), f(y0, 180), f(x1, 13), f(y1, 180)), fill=0)
    ref.paste(Image.merge('HSV', (hu.point(lambda x: 150), sa, va)).convert('RGB'), (0, 0), jaune)
    w, h = 370, 370 * ref.height / ref.width
    mixer = ref.resize(tuple(p(w, h)), Image.LANCZOS).convert('RGBA')
    mask = Image.new('L', mixer.size, 0)
    ImageDraw.Draw(mask).rounded_rectangle(p(14, 12, w - 14, h - 10), 30 * K, fill=255)
    mixer.putalpha(mask.filter(ImageFilter.GaussianBlur(9 * K)))
    img.alpha_composite(mixer, tuple(p((LW - w) / 2, 180)))
    d = ImageDraw.Draw(img)

    # quatre points forts
    items = [('wave', 'Faders par', 'application'), ('sliders', 'Réglages', 'RGB et profils'),
             ('pads', 'Soundboard', '4 pads'), ('bolt', 'Très', 'léger')]
    for i, (icon, l1, l2) in enumerate(items):
        cx = 58 + i * 93
        box(d, cx - 24, 410, cx + 24, 450, 8, outline=(0, 92, 184), w=1.2)
        draw_icon(d, icon, cx, 430)
        text(d, cx, 470, l1, 'Regular', 11, WHITE, 'ms')
        text(d, cx, 484, l2, 'Regular', 11, WHITE, 'ms')
    return img

def draw_icon(d, name, cx, cy, c=BLUE):
    if name == 'wave':
        for i, h in enumerate((5, 11, 17, 9, 13, 5)):
            line(d, [(cx - 12.5 + i * 5, cy - h / 2), (cx - 12.5 + i * 5, cy + h / 2)], c, 2.4)
    elif name == 'sliders':
        for y, k in ((-8, 4), (0, -5), (8, 2)):
            line(d, [(cx - 12, cy + y), (cx + 12, cy + y)], c, 2)
            d.ellipse(p(cx + k - 3.5, cy + y - 3.5, cx + k + 3.5, cy + y + 3.5), fill=(11, 11, 12), outline=c, width=2 * K)
    elif name == 'pads':
        for dx in (-11, 2):
            for dy in (-11, 2):
                box(d, cx + dx, cy + dy, cx + dx + 9, cy + dy + 9, 2.5, outline=c, w=2)
    elif name == 'bolt':
        d.polygon([tuple(p(cx + x, cy + y)) for x, y in ((3, -14), (-9, 2), (-1, 2), (-4, 14), (9, -3), (1, -3))], fill=c)

# ---------------------------------------------------------------- panneau droit
RW = W - LW

def right_base():
    img = Image.new('RGBA', (RW * K, H * K), BG + (255,))
    glow(img, lambda d, c: d.line(p(RW + 20, 190, RW - 150, 320), fill=c, width=5 * K), (0, 130, 255, 110), 5)
    d = ImageDraw.Draw(img)
    line(d, [(RW + 4, 200), (RW - 44, 236)], (0, 92, 184), 1.0)
    line(d, [(10, 437), (RW - 18, 437)], LINE, 1)
    # pied : icône du logiciel et mention d'indépendance
    img.alpha_composite(app_icon(30), tuple(p(30, 456)))
    d = ImageDraw.Draw(img)
    text(d, 68, 470, 'G3 Control', 'Bold', 13, WHITE)
    text(d, 68, 485, 'Non affilié à MAONO', 'Regular', 9.5, GREY)
    return img

def header(d, l1, l2, icon='download'):
    box(d, 33, 30, 98, 96, 11, outline=BLUE, w=1.6)
    cx, cy = 65.5, 63
    if icon == 'download':
        d.polygon([tuple(p(*a)) for a in ((cx - 4, cy - 17), (cx + 4, cy - 17), (cx + 4, cy - 3), (cx + 12, cy - 3), (cx, cy + 10), (cx - 12, cy - 3), (cx - 4, cy - 3))], fill=BLUE)
        line(d, [(cx - 15, cy + 10), (cx - 15, cy + 17), (cx + 15, cy + 17), (cx + 15, cy + 10)], BLUE, 4)
    elif icon == 'folder':
        d.polygon([tuple(p(*a)) for a in ((cx - 18, cy - 14), (cx - 5, cy - 14), (cx, cy - 8), (cx + 18, cy - 8), (cx + 18, cy + 15), (cx - 18, cy + 15))], outline=BLUE, width=3 * K)
    else:
        line(d, [(cx - 16, cy + 1), (cx - 5, cy + 12), (cx + 17, cy - 11)], BLUE, 6)
    text(d, 122, 61, l1, 'Bold', 28, WHITE)
    text(d, 122, 94, l2, 'ExtraBold', 28, BLUE)

def paragraph(d, y, lines, size=13.5, color=WHITE, gap=19, x=36):
    for i, s in enumerate(lines):
        assert x + width(s, 'Regular', size) < RW - 12, s
        text(d, x, y + i * gap, s, 'Regular', size, color)

def checklist(d):
    box(d, 36, 212, RW - 30, 299, 9, fill=CARD, outline=LINE, w=1)
    for i, s in enumerate(('Pour Windows 10 et 11 (64 bits)', 'Câble audio virtuel VB-CABLE pour Discord', 'Interface en français')):
        y = 233 + i * 23
        d.ellipse(p(54, y - 9, 72, y + 9), fill=BLUE)
        line(d, [(58.5, y + 0.5), (61.8, y + 4), (67.8, y - 3.5)], (255, 255, 255), 2.2)
        text(d, 93, y + 5, s, 'Regular', 13.5)

def page_welcome():
    img = right_base(); d = ImageDraw.Draw(img)
    header(d, 'Installation de', 'G3 Control')
    paragraph(d, 140, ['Bienvenue dans l’assistant d’installation de G3 Control.'], 15)
    paragraph(d, 170, ['Ce programme installe le logiciel de contrôle de votre table', 'de mixage MAONO G3 sur votre ordinateur.'])
    checklist(d)
    paragraph(d, 334, ['Si le câble audio manque, il est téléchargé et installé.', 'Windows vous demandera alors de confirmer.'], 12, GREY, 17)
    paragraph(d, 380, ['VB-CABLE est un logiciel de VB-Audio, donationware : vb-cable.com'], 11, GREY)
    return img

def page_folder():
    img = right_base(); d = ImageDraw.Draw(img)
    header(d, 'Choisissez', 'le dossier', 'folder')
    paragraph(d, 150, ['G3 Control sera installé dans ce dossier.'], 15)
    box(d, 36, 172, 420, 208, 8, fill=(32, 32, 34), outline=LINE)
    paragraph(d, 300, ['Un raccourci est ajouté dans le menu Démarrer.', 'Vos réglages et vos profils sont conservés.'], 12.5, GREY)
    text(d, 66, 252, 'Créer un raccourci sur le bureau', 'Regular', 13.5)
    paragraph(d, 380, ['Espace nécessaire : environ 5 Mo.'], 11, GREY)
    return img

def page_install():
    img = right_base(); d = ImageDraw.Draw(img)
    header(d, 'Installation de', 'G3 Control')
    paragraph(d, 140, ['Bienvenue dans l’assistant d’installation de G3 Control.'], 15)
    paragraph(d, 170, ['Ce programme installe le logiciel de contrôle de votre table', 'de mixage MAONO G3 sur votre ordinateur.'])
    checklist(d)
    text(d, 36, 336, 'Installation en cours…', 'Bold', 16)
    text(d, 36, 355, 'Veuillez patienter pendant que le logiciel est installé.', 'Regular', 12, GREY)
    box(d, 36, 368, 478, 383, 7.5, fill=(45, 45, 47))
    return img

def page_done(kind):
    img = right_base(); d = ImageDraw.Draw(img)
    header(d, 'Installation', 'terminée', 'check')
    paragraph(d, 150, ['G3 Control est installé sur votre ordinateur.'], 15)
    if kind == 'reboot':
        paragraph(d, 190, ['Le câble audio VB-CABLE est installé.', 'Redémarrez le PC pour l’activer.'], 14, WHITE, 21)
        paragraph(d, 248, ['Après le redémarrage, si vous n’entendez plus rien, choisissez à', 'nouveau votre casque dans les réglages de son de Windows.', '', 'Dans Discord, choisissez CABLE Output comme micro.'], 12.5, GREY)
    elif kind == 'nocable':
        paragraph(d, 190, ['Le câble audio VB-CABLE n’a pas été installé.'], 14, (255, 150, 90))
        paragraph(d, 222, ['Les faders, les boutons et le RGB fonctionnent sans lui.', 'Pour envoyer les sons vers Discord : ouvrez G3 Control,', 'page Soundboard, puis « Installer le câble virtuel ».'], 12.5, GREY)
    else:
        paragraph(d, 190, ['Le câble audio est déjà présent.'], 14)
        paragraph(d, 222, ['Branchez votre table MAONO G3 puis lancez le logiciel.', 'G3 Control démarre aussi avec Windows, près de l’horloge.'], 12.5, GREY)
    return img

# ---------------------------------------------------------------- boutons et petits éléments
def button(label, w, kind, hover):
    h = 36
    img = Image.new('RGBA', (w * K, h * K), BG + (255,))
    d = ImageDraw.Draw(img)
    if kind == 'primary':
        box(d, 0, 0, w, h, 8, fill=(58, 142, 255) if hover else (16, 112, 245))
        color = (255, 255, 255)
    else:
        edge = BLUE if kind == 'outline' else (110, 110, 114)
        box(d, 0.5, 0.5, w - 0.5, h - 0.5, 8, fill=(14, 34, 66) if hover and kind == 'outline' else (38, 38, 40) if hover else BG, outline=edge, w=1.6)
        color = WHITE
    assert width(label, 'SemiBold', 13.5) < w - 14, label
    text(d, w / 2, h / 2 + 0.5, label, 'SemiBold', 13.5, color, 'mm')
    return img

def checkbox(on):
    img = Image.new('RGBA', (20 * K, 20 * K), BG + (255,))
    d = ImageDraw.Draw(img)
    if on:
        box(d, 0, 0, 20, 20, 5, fill=BLUE)
        line(d, [(4.5, 10.5), (8.5, 14.5), (15.5, 6)], (255, 255, 255), 2.6)
    else:
        box(d, 0.5, 0.5, 19.5, 19.5, 5, outline=(130, 130, 134), w=1.4)
    return img

def fill_bar():
    img = Image.new('RGBA', (442 * K, 15 * K), (45, 45, 47, 255))
    d = ImageDraw.Draw(img)
    d.rounded_rectangle(p(0, 0, 460, 15), int(7.5 * K), fill=BLUE)
    # coins gauches sur le fond de la page
    mask = Image.new('L', img.size, 0)
    ImageDraw.Draw(mask).rounded_rectangle(p(0, 0, 460, 15), int(7.5 * K), fill=255)
    base = Image.new('RGBA', img.size, BG + (255,))
    base.paste(img, (0, 0), mask)
    return base

def spinner(step):
    img = Image.new('RGBA', (24 * K, 24 * K), BG + (255,))
    d = ImageDraw.Draw(img)
    import math
    for i in range(8):
        a = i / 8 * 2 * math.pi
        t = ((i - step) % 8) / 7
        c = tuple(int(BG[k] + (BLUE[k] - BG[k]) * (0.18 + 0.82 * t)) for k in range(3))
        x, y = 12 + 9 * math.cos(a), 12 + 9 * math.sin(a)
        d.ellipse(p(x - 2.3, y - 2.3, x + 2.3, y + 2.3), fill=c)
    return img

BUTTONS = {'next': ('Suivant', 110, 'primary'), 'install': ('Installer', 110, 'primary'), 'cancel': ('Annuler', 110, 'outline'),
           'back': ('Retour', 88, 'grey'), 'browse': ('Parcourir', 100, 'grey'), 'finish': ('Terminer', 100, 'grey'),
           'launch': ('Lancer G3 Control', 160, 'primary'), 'reboot': ('Redémarrer maintenant', 186, 'outline')}

def main():
    os.makedirs(OUT, exist_ok=True)
    pics = {'left': left_panel(), 'welcome': page_welcome(), 'folder': page_folder(), 'installing': page_install(),
            'done_ok': page_done('ok'), 'done_reboot': page_done('reboot'), 'done_nocable': page_done('nocable'),
            'check0': checkbox(False), 'check1': checkbox(True), 'bar': fill_bar()}
    for name, (label, w, kind) in BUTTONS.items():
        pics['b_' + name] = button(label, w, kind, False)
        pics['h_' + name] = button(label, w, kind, True)
    for i in range(8):
        pics['spin%d' % i] = spinner(i)
    for scale in (100, 125, 150, 175, 200):
        for name, img in pics.items():
            size = (round(img.width / K * scale / 100), round(img.height / K * scale / 100))
            img.convert('RGB').resize(size, Image.LANCZOS).save('%s/%s_%d.bmp' % (OUT, name, scale))
    # aperçu pour relecture
    prev = Image.new('RGB', (W * 2, H * 4), (255, 0, 0))
    for n, page in enumerate(('welcome', 'folder', 'installing', 'done_reboot')):
        prev.paste(pics['left'].convert('RGB').resize((LW * 2, H * 2), Image.LANCZOS) if n < 0 else pics['left'].convert('RGB').resize((LW, H), Image.LANCZOS), (0, H * n))
        prev.paste(pics[page].convert('RGB').resize((RW, H), Image.LANCZOS), (LW, H * n))
    prev.crop((0, 0, W, H * 4)).save('apercu.png')

main()
