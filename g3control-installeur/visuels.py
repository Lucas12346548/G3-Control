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

# ---------------------------------------------------------------- textes dans les trois langues
LANG = 'fr'
def T(fr, en, es): return {'fr': fr, 'en': en, 'es': es}[LANG]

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
    text(d, x + 66, 78, T('POUR TABLE MAONO G3', 'FOR THE MAONO G3 MIXER', 'PARA LA MESA MAONO G3'), 'SemiBold', 11.5, WHITE)

    # accroche
    text(d, LW / 2 - 4, 128, T('Prenez le contrôle', 'Take control', 'Toma el control'), 'Italic', 25, WHITE, 'ms')
    a, b = T(('de votre ', 'son'), ('of your ', 'sound'), ('de tu ', 'sonido'))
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
    items = [('wave', *T(('Faders par', 'application'), ('One fader', 'per app'), ('Un fader', 'por app'))),
             ('sliders', *T(('Réglages', 'RGB et profils'), ('RGB and', 'profiles'), ('RGB y', 'perfiles'))),
             ('pads', 'Soundboard', '4 pads'), ('bolt', *T(('Très', 'léger'), ('Very', 'light'), ('Muy', 'ligero')))]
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
    text(d, 68, 485, T('Non affilié à MAONO', 'Not affiliated with MAONO', 'Sin relación con MAONO'), 'Regular', 9.5, GREY)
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
    for i, s in enumerate((T('Pour Windows 10 et 11 (64 bits)', 'For Windows 10 and 11 (64-bit)', 'Para Windows 10 y 11 (64 bits)'),
                           T('Câble audio virtuel VB-CABLE pour Discord', 'VB-CABLE virtual audio cable for Discord', 'Cable de audio virtual VB-CABLE para Discord'),
                           T('En français, anglais et espagnol', 'In English, French and Spanish', 'En español, inglés y francés'))):
        y = 233 + i * 23
        d.ellipse(p(54, y - 9, 72, y + 9), fill=BLUE)
        line(d, [(58.5, y + 0.5), (61.8, y + 4), (67.8, y - 3.5)], (255, 255, 255), 2.2)
        text(d, 93, y + 5, s, 'Regular', 13.5)

def intro(d):
    paragraph(d, 140, [T('Bienvenue dans l’assistant d’installation de G3 Control.', 'Welcome to the G3 Control setup wizard.', 'Bienvenido al asistente de instalación de G3 Control.')], 15)
    paragraph(d, 170, T(['Ce programme installe le logiciel de contrôle de votre table', 'de mixage MAONO G3 sur votre ordinateur.'],
                        ['This program installs the control software for your', 'MAONO G3 mixer on your computer.'],
                        ['Este programa instala en tu ordenador el software de', 'control de tu mesa de mezclas MAONO G3.']))

def page_welcome():
    img = right_base(); d = ImageDraw.Draw(img)
    header(d, T('Installation de', 'Installing', 'Instalación de'), 'G3 Control')
    intro(d)
    checklist(d)
    paragraph(d, 334, T(['Si le câble audio manque, il est téléchargé et installé.', 'Windows vous demandera alors de confirmer.'],
                        ['If the audio cable is missing, it is downloaded and installed.', 'Windows will then ask you to confirm.'],
                        ['Si falta el cable de audio, se descarga y se instala.', 'Windows te pedirá entonces que lo confirmes.']), 12, GREY, 17)
    paragraph(d, 380, [T('VB-CABLE est un logiciel de VB-Audio, donationware : vb-cable.com', 'VB-CABLE is software by VB-Audio, donationware: vb-cable.com', 'VB-CABLE es un programa de VB-Audio, donationware: vb-cable.com')], 11, GREY)
    return img

def page_folder():
    img = right_base(); d = ImageDraw.Draw(img)
    header(d, T('Choisissez', 'Choose', 'Elige'), T('le dossier', 'the folder', 'la carpeta'), 'folder')
    paragraph(d, 150, [T('G3 Control sera installé dans ce dossier.', 'G3 Control will be installed in this folder.', 'G3 Control se instalará en esta carpeta.')], 15)
    box(d, 36, 172, 420, 208, 8, fill=(32, 32, 34), outline=LINE)
    paragraph(d, 300, T(['Un raccourci est ajouté dans le menu Démarrer.', 'Vos réglages et vos profils sont conservés.'],
                        ['A shortcut is added to the Start menu.', 'Your settings and profiles are kept.'],
                        ['Se añade un acceso directo al menú Inicio.', 'Tus ajustes y perfiles se conservan.']), 12.5, GREY)
    text(d, 66, 252, T('Créer un raccourci sur le bureau', 'Create a desktop shortcut', 'Crear un acceso directo en el escritorio'), 'Regular', 13.5)
    paragraph(d, 380, [T('Espace nécessaire : environ 5 Mo.', 'Space needed: about 5 MB.', 'Espacio necesario: unos 5 MB.')], 11, GREY)
    return img

def page_install():
    img = right_base(); d = ImageDraw.Draw(img)
    header(d, T('Installation de', 'Installing', 'Instalación de'), 'G3 Control')
    intro(d)
    checklist(d)
    text(d, 36, 336, T('Installation en cours…', 'Installing…', 'Instalando…'), 'Bold', 16)
    text(d, 36, 355, T('Veuillez patienter pendant que le logiciel est installé.', 'Please wait while the software is installed.', 'Espera mientras se instala el programa.'), 'Regular', 12, GREY)
    box(d, 36, 368, 478, 383, 7.5, fill=(45, 45, 47))
    return img

def page_done(kind):
    img = right_base(); d = ImageDraw.Draw(img)
    header(d, T('Installation', 'Setup', 'Instalación'), T('terminée', 'complete', 'completada'), 'check')
    paragraph(d, 150, [T('G3 Control est installé sur votre ordinateur.', 'G3 Control is installed on your computer.', 'G3 Control está instalado en tu ordenador.')], 15)
    if kind == 'reboot':
        paragraph(d, 190, T(['Le câble audio VB-CABLE est installé.', 'Redémarrez le PC pour l’activer.'],
                            ['The VB-CABLE audio cable is installed.', 'Restart the PC to turn it on.'],
                            ['El cable de audio VB-CABLE está instalado.', 'Reinicia el PC para activarlo.']), 14, WHITE, 21)
        paragraph(d, 248, T(['Après le redémarrage, si vous n’entendez plus rien, choisissez à', 'nouveau votre casque dans les réglages de son de Windows.', '', 'Dans Discord, choisissez CABLE Output comme micro.'],
                            ['After restarting, if you hear nothing, pick your headphones', 'again in the Windows sound settings.', '', 'In Discord, choose CABLE Output as the microphone.'],
                            ['Si después de reiniciar no oyes nada, vuelve a elegir tus', 'auriculares en los ajustes de sonido de Windows.', '', 'En Discord, elige CABLE Output como micrófono.']), 12.5, GREY)
    elif kind == 'nocable':
        paragraph(d, 190, [T('Le câble audio VB-CABLE n’a pas été installé.', 'The VB-CABLE audio cable was not installed.', 'El cable de audio VB-CABLE no se ha instalado.')], 14, (255, 150, 90))
        paragraph(d, 222, T(['Les faders, les boutons et le RGB fonctionnent sans lui.', 'Pour envoyer les sons vers Discord : ouvrez G3 Control,', 'page Soundboard, puis « Installer le câble ».'],
                            ['The faders, buttons and RGB work without it.', 'To send sounds to Discord: open G3 Control,', 'Soundboard page, then “Install cable”.'],
                            ['Los faders, los botones y el RGB funcionan sin él.', 'Para enviar sonidos a Discord: abre G3 Control,', 'página Soundboard y «Instalar cable».']), 12.5, GREY)
    else:
        paragraph(d, 190, [T('Le câble audio est déjà présent.', 'The audio cable is already there.', 'El cable de audio ya está instalado.')], 14)
        paragraph(d, 222, T(['Branchez votre table MAONO G3 puis lancez le logiciel.', 'G3 Control démarre aussi avec Windows, près de l’horloge.'],
                            ['Plug in your MAONO G3 mixer, then start the app.', 'G3 Control also starts with Windows, near the clock.'],
                            ['Conecta tu mesa MAONO G3 y abre el programa.', 'G3 Control también arranca con Windows, junto al reloj.']), 12.5, GREY)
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

BUTTONS = {'next': (('Suivant', 'Next', 'Siguiente'), 110, 'primary'), 'install': (('Installer', 'Install', 'Instalar'), 110, 'primary'),
           'cancel': (('Annuler', 'Cancel', 'Cancelar'), 110, 'outline'), 'back': (('Retour', 'Back', 'Atrás'), 88, 'grey'),
           'browse': (('Parcourir', 'Browse', 'Examinar'), 100, 'grey'), 'finish': (('Terminer', 'Finish', 'Finalizar'), 100, 'grey'),
           'launch': (('Lancer G3 Control', 'Open G3 Control', 'Abrir G3 Control'), 160, 'primary'),
           'reboot': (('Redémarrer maintenant', 'Restart now', 'Reiniciar ahora'), 186, 'outline')}

def save(name, img, scale):
    size = (round(img.width / K * scale / 100), round(img.height / K * scale / 100))
    img.convert('RGB').resize(size, Image.LANCZOS).save('%s/%s_%d.bmp' % (OUT, name, scale))

def pictures():
    pics = {'left': left_panel(), 'welcome': page_welcome(), 'folder': page_folder(), 'installing': page_install(),
            'done_ok': page_done('ok'), 'done_reboot': page_done('reboot'), 'done_nocable': page_done('nocable')}
    for name, (labels, w, kind) in BUTTONS.items():
        pics['b_' + name] = button(T(*labels), w, kind, False)
        pics['h_' + name] = button(T(*labels), w, kind, True)
    return pics

def main():
    global LANG
    os.makedirs(OUT, exist_ok=True)
    # ce qui ne contient pas de texte : une seule fois
    shared = {'check0': checkbox(False), 'check1': checkbox(True), 'bar': fill_bar()}
    for i in range(8):
        shared['spin%d' % i] = spinner(i)
    scales = (100, 125, 150, 175, 200)
    for name, img in shared.items():
        for scale in scales:
            save(name, img, scale)
    for LANG in ('fr', 'en', 'es'):
        pics = pictures()
        for name, img in pics.items():
            for scale in scales:
                save('%s_%s' % (name, LANG), img, scale)
        preview(pics)

def preview(pics):
    # aperçu pour relecture
    prev = Image.new('RGB', (W * 2, H * 4), (255, 0, 0))
    for n, page in enumerate(('welcome', 'folder', 'installing', 'done_reboot')):
        prev.paste(pics['left'].convert('RGB').resize((LW * 2, H * 2), Image.LANCZOS) if n < 0 else pics['left'].convert('RGB').resize((LW, H), Image.LANCZOS), (0, H * n))
        prev.paste(pics[page].convert('RGB').resize((RW, H), Image.LANCZOS), (LW, H * n))
    prev.crop((0, 0, W, H * 4)).save('apercu_%s.png' % LANG)

main()
