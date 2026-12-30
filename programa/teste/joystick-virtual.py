# Teste do joystick: cria um controle virtual (uinput) igual ao de Xbox 360, aperta botões e tira fotos da tela.
# Uso (com o programa aberto e DISPLAY apontando para a tela dele): python3 joystick-virtual.py criar | <pasta das fotos>
import sys, time, subprocess
from evdev import UInput, AbsInfo, ecodes as e
P = sys.argv[1]
cap = {e.EV_KEY: [e.BTN_SOUTH, e.BTN_EAST, e.BTN_NORTH, e.BTN_WEST, e.BTN_TL, e.BTN_TR, e.BTN_SELECT, e.BTN_START, e.BTN_MODE, e.BTN_THUMBL, e.BTN_THUMBR],
       e.EV_ABS: [(a, AbsInfo(0, -32768, 32767, 16, 128, 0)) for a in (e.ABS_X, e.ABS_Y, e.ABS_RX, e.ABS_RY)] +
                 [(a, AbsInfo(0, 0, 255, 0, 0, 0)) for a in (e.ABS_Z, e.ABS_RZ)] + [(a, AbsInfo(0, -1, 1, 0, 0, 0)) for a in (e.ABS_HAT0X, e.ABS_HAT0Y)]}
ui = UInput(cap, name='Microsoft X-Box 360 pad', vendor=0x045e, product=0x028e, version=0x0110, bustype=3)
time.sleep(4)
def tecla(b, t=.08): ui.write(e.EV_KEY, b, 1); ui.syn(); time.sleep(t); ui.write(e.EV_KEY, b, 0); ui.syn(); time.sleep(.5)
def seta(x, y, t=.08):
    a, v = (e.ABS_HAT0X, x) if x else (e.ABS_HAT0Y, y)
    ui.write(e.EV_ABS, a, v); ui.syn(); time.sleep(t); ui.write(e.EV_ABS, a, 0); ui.syn(); time.sleep(.5)
def foto(n): subprocess.run(['import', '-window', 'root', '%s/%s.png' % (P, n)])
foto('0-inicio')
seta(0, 1); seta(0, 1); foto('1-direcional')
ui.write(e.EV_ABS, e.ABS_Y, 32767); ui.syn(); time.sleep(.1); ui.write(e.EV_ABS, e.ABS_Y, 0); ui.syn(); time.sleep(.5); foto('2-alavanca')
tecla(e.BTN_EAST); seta(0, -1); seta(0, -1); seta(0, -1); seta(0, -1); seta(0, -1); foto('3-busca'); tecla(e.BTN_SOUTH); foto('4-botao-A'); tecla(e.BTN_EAST)
tecla(e.BTN_NORTH); foto('5-botao-de-cima'); tecla(e.BTN_WEST); foto('6-botao-da-esquerda')
for i in range(2): ui.write(e.EV_ABS, e.ABS_RZ, 255); ui.syn(); time.sleep(.1); ui.write(e.EV_ABS, e.ABS_RZ, 0); ui.syn(); time.sleep(.4)
foto('7-volume')
ui.write(e.EV_KEY, e.BTN_SELECT, 1); ui.syn(); time.sleep(.1); ui.write(e.EV_KEY, e.BTN_START, 1); ui.syn(); time.sleep(.3)
ui.write(e.EV_KEY, e.BTN_START, 0); ui.write(e.EV_KEY, e.BTN_SELECT, 0); ui.syn(); time.sleep(4); foto('8-saiu')
