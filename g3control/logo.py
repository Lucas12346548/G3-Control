# Fabrique icon.ico et icon.rgba à partir de logo.png (fond noir autour du carré arrondi)
from PIL import Image, ImageDraw
src = Image.open("logo.png").convert("RGB")
box, r, k = (70, 64, 1184, 1190), 218, 4          # carré bleu, rogné de 2 px pour éviter le liseré noir
im = src.crop(box).convert("RGBA")
mask = Image.new("L", (im.width * k, im.height * k), 0)
ImageDraw.Draw(mask).rounded_rectangle((0, 0, mask.width - 1, mask.height - 1), r * k, fill=255)
im.putalpha(mask.resize(im.size, Image.LANCZOS))
def taille(n): return im.resize((n, n), Image.LANCZOS)
tailles = [256, 128, 64, 48, 40, 32, 24, 20, 16]
taille(256).save("icon.ico", sizes=[(n, n) for n in tailles], append_images=[taille(n) for n in tailles[1:]])
open("icon.rgba", "wb").write(taille(64).tobytes())
open("assets/logo128.rgba", "wb").write(taille(128).tobytes())
