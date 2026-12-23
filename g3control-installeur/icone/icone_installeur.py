# Icône de l'installateur à partir de l'image fournie par Lucas (chatgpt.png) : recadrage et bords nets
from PIL import Image, ImageChops, ImageDraw
src = Image.open('chatgpt.png').convert('RGBA').crop((83, 98, 1171, 1156)).resize((1024, 1024), Image.LANCZOS)
k = 4
mask = Image.new('L', (1024 * k, 1024 * k), 0)
ImageDraw.Draw(mask).rounded_rectangle([7 * k, 7 * k, 1017 * k, 1017 * k], 200 * k, fill=255)
mask = mask.resize((1024, 1024), Image.LANCZOS)
src.putalpha(ImageChops.multiply(src.getchannel('A'), mask))
src.save('installeur.png')
src.save('installeur.ico', sizes=[(n, n) for n in (16, 20, 24, 32, 40, 48, 64, 128, 256)])
