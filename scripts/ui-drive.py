"""Drives the Linux build of Supreme (an X11 window, e.g. WSLg) through XTEST,
for checking UI changes: typing, shortcuts, the palette, screenshots.
Needs python-xlib (`pip install python-xlib` in .local-venv) and ImageMagick.

usage: scripts/ui-drive.py OUTDIR STEP...
  a step is one of:
    type:TEXT        type text (\\n for Enter)
    key:COMBO        e.g. key:ctrl+shift+p, key:Return, key:ctrl+Home
    wheel:X,Y,up|down[,N]  scroll the mouse wheel N notches (default 3)
    click:X,Y[,right][,ctrl][,double] click at a point in the window (window
                     pixels): right button, Ctrl held, double-click
    sleep:SECONDS
    shot:NAME        screenshot of the Supreme window only -> OUTDIR/NAME.png
"""
import subprocess
import sys
import time

from Xlib import X, XK, display
from Xlib.ext import xtest

d = display.Display()
root = d.screen().root


def find_window():
    def walk(w):
        try:
            name = w.get_wm_name()
        except Exception:
            name = None
        if isinstance(name, bytes):
            name = name.decode(errors="ignore")
        if name and "Sup?!" in name:
            return w
        try:
            children = w.query_tree().children
        except Exception:
            return None
        for c in children:
            r = walk(c)
            if r:
                return r
        return None

    for _ in range(50):
        w = walk(root)
        if w:
            return w
        time.sleep(0.2)
    sys.exit("Supreme window not found")


win = find_window()


def focus():
    win.set_input_focus(X.RevertToParent, X.CurrentTime)
    win.configure(stack_mode=X.Above)
    d.sync()
    time.sleep(0.15)


MODS = {"ctrl": "Control_L", "shift": "Shift_L", "alt": "Alt_L"}


def press(keysym, mods=()):
    kc = d.keysym_to_keycode(keysym)
    if not kc:
        raise SystemExit(f"no keycode for keysym {keysym}")
    mod_codes = [d.keysym_to_keycode(XK.string_to_keysym(MODS[m])) for m in mods]
    for m in mod_codes:
        xtest.fake_input(d, X.KeyPress, m)
    xtest.fake_input(d, X.KeyPress, kc)
    xtest.fake_input(d, X.KeyRelease, kc)
    for m in reversed(mod_codes):
        xtest.fake_input(d, X.KeyRelease, m)
    d.sync()
    time.sleep(0.03)


NAMES = {" ": "space", "\n": "Return", "\t": "Tab"}


def type_text(text):
    for ch in text:
        name = NAMES.get(ch)
        keysym = XK.string_to_keysym(name) if name else XK.string_to_keysym(ch)
        if keysym == 0:
            keysym = ord(ch)
        kc = d.keysym_to_keycode(keysym)
        shift = d.keycode_to_keysym(kc, 0) != keysym
        press(keysym, ("shift",) if shift else ())


def key(combo):
    parts = combo.split("+")
    mods, name = parts[:-1], parts[-1]
    keysym = XK.string_to_keysym(name)
    if keysym == 0 and len(name) == 1:
        keysym = ord(name)
    press(keysym, mods)


def click(arg):
    parts = arg.split(",")
    x, y = int(parts[0]), int(parts[1])
    button = 3 if "right" in parts[2:] else 1
    ctrl = d.keysym_to_keycode(XK.string_to_keysym("Control_L")) if "ctrl" in parts[2:] else None
    pos = root.translate_coords(win, x, y)
    if ctrl:
        xtest.fake_input(d, X.KeyPress, ctrl)
    xtest.fake_input(d, X.MotionNotify, x=pos.x, y=pos.y)
    d.sync()
    time.sleep(0.15)
    for _ in range(2 if "double" in parts[2:] else 1):
        xtest.fake_input(d, X.ButtonPress, button)
        xtest.fake_input(d, X.ButtonRelease, button)
        d.sync()
        time.sleep(0.05)
    if ctrl:
        time.sleep(0.1)
        xtest.fake_input(d, X.KeyRelease, ctrl)
        d.sync()


def wheel(arg):
    """X,Y,up|down[,N]: N mouse-wheel notches at a point in the window."""
    parts = arg.split(",")
    x, y, way = int(parts[0]), int(parts[1]), parts[2]
    n = int(parts[3]) if len(parts) > 3 else 3
    pos = root.translate_coords(win, x, y)
    xtest.fake_input(d, X.MotionNotify, x=pos.x, y=pos.y)
    d.sync()
    time.sleep(0.1)
    button = 4 if way == "up" else 5
    for _ in range(n):
        xtest.fake_input(d, X.ButtonPress, button)
        xtest.fake_input(d, X.ButtonRelease, button)
        d.sync()
        time.sleep(0.05)


out = sys.argv[1]
for step in sys.argv[2:]:
    kind, _, arg = step.partition(":")
    focus()
    if kind == "type":
        type_text(arg.replace("\\n", "\n"))
    elif kind == "key":
        key(arg)
    elif kind == "click":
        click(arg)
    elif kind == "wheel":
        wheel(arg)
    elif kind == "sleep":
        time.sleep(float(arg))
    elif kind == "shot":
        time.sleep(0.4)
        subprocess.run(["import", "-window", hex(win.id), f"{out}/{arg}.png"], check=True)
    else:
        sys.exit(f"unknown step {step}")
    time.sleep(0.15)
