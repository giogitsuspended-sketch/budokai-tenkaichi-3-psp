"""El icono de las aplicaciones, dibujado aquí (no sale del juego): python icono.py icono.icns. Necesita Pillow."""
import sys
from PIL import Image, ImageDraw, ImageFilter

L = 2048
im = Image.new("RGBA", (L, L), (0, 0, 0, 0))
m = Image.new("L", (L, L), 0)
ImageDraw.Draw(m).rounded_rectangle((200, 200, L - 200, L - 200), 370, fill=255)
cielo = Image.new("RGBA", (1, L))
for y in range(L):
    k = y / L
    cielo.putpixel((0, y), (int(35 + 150 * k), int(118 + 110 * k), int(210 + 40 * k), 255))
im.paste(cielo.resize((L, L)), (0, 0), m)
d = ImageDraw.Draw(im)
d.ellipse((400, 400, 1648, 1648), fill=(124, 18, 8, 255))
d.ellipse((450, 450, 1598, 1598), fill=(255, 154, 31, 255))
luz = Image.new("RGBA", (L, L), (255, 210, 122, 0))
ImageDraw.Draw(luz).ellipse((600, 540, 1100, 900), fill=(255, 226, 160, 230))
im.alpha_composite(luz.filter(ImageFilter.GaussianBlur(60)))
ImageDraw.Draw(im).polygon([(1130, 590), (770, 1090), (1000, 1090), (930, 1480), (1290, 960), (1060, 960)], fill=(185, 24, 10, 255))
im.resize((1024, 1024), Image.LANCZOS).save(sys.argv[1])
