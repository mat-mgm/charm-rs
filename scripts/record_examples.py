#!/usr/bin/env python3
"""
Record live PTY executions of charm-rs TUI examples and render them into
high-DPI PNG screenshots, animated GIFs, and MP4 videos under assets/.
"""

import codecs
import fcntl
import os
import pty
import select
import signal
import struct
import subprocess
import termios
import time
from pathlib import Path
from typing import List, Optional, Tuple

from PIL import Image, ImageDraw, ImageFont
from wcwidth import wcwidth

ROOT = Path(__file__).resolve().parent.parent
ASSETS = ROOT / "assets"
TARGET_RELEASE = ROOT / "target" / "release"

COLS = 100
ROWS = 30

BG_CANVAS = (30, 30, 46)       # #1E1E2E
BG_FRAME = (17, 17, 27)        # #11111B
BG_TITLEBAR = (24, 24, 37)     # #181825
FG_DEFAULT = (205, 214, 244)   # #CDD6F4
BORDER_OUTER = (69, 71, 90)    # #45475A

ANSI_16 = [
    (69, 71, 90),     # 0 black
    (243, 139, 168),  # 1 red
    (166, 227, 161),  # 2 green
    (249, 226, 175),  # 3 yellow
    (137, 180, 250),  # 4 blue
    (245, 194, 231),  # 5 magenta
    (148, 226, 213),  # 6 cyan
    (186, 194, 222),  # 7 white
    (88, 91, 112),    # 8 bright black
    (243, 139, 168),  # 9 bright red
    (166, 227, 161),  # 10 bright green
    (249, 226, 175),  # 11 bright yellow
    (137, 180, 250),  # 12 bright blue
    (245, 194, 231),  # 13 bright magenta
    (148, 226, 213),  # 14 bright cyan
    (205, 214, 244),  # 15 bright white
]


def ansi256_to_rgb(n: int) -> Tuple[int, int, int]:
    if n < 16:
        return ANSI_16[n]
    if n < 232:
        n -= 16
        r = n // 36
        g = (n % 36) // 6
        b = n % 6
        levels = [0, 95, 135, 175, 215, 255]
        return (levels[r], levels[g], levels[b])
    v = 8 + (n - 232) * 10
    return (v, v, v)


class Cell:
    __slots__ = ("ch", "fg", "bg", "bold", "dim", "italic", "underline", "reverse", "strike", "wide_cont")

    def __init__(self, ch: str = " "):
        self.ch = ch
        self.fg: Optional[Tuple[int, int, int]] = None
        self.bg: Optional[Tuple[int, int, int]] = None
        self.bold = False
        self.dim = False
        self.italic = False
        self.underline = False
        self.reverse = False
        self.strike = False
        self.wide_cont = False

    def copy_from(self, other: "Cell"):
        self.ch = other.ch
        self.fg = other.fg
        self.bg = other.bg
        self.bold = other.bold
        self.dim = other.dim
        self.italic = other.italic
        self.underline = other.underline
        self.reverse = other.reverse
        self.strike = other.strike
        self.wide_cont = other.wide_cont

    def clone(self) -> "Cell":
        c = Cell(self.ch)
        c.copy_from(self)
        return c


class TerminalEmulator:
    def __init__(self, cols: int = COLS, rows: int = ROWS):
        self.cols = cols
        self.rows = rows
        self.main_grid = [[Cell() for _ in range(cols)] for _ in range(rows)]
        self.alt_grid = [[Cell() for _ in range(cols)] for _ in range(rows)]
        self.use_alt = False
        self.cx = 0
        self.cy = 0
        self.saved_cursor = (0, 0)

        self.fg: Optional[Tuple[int, int, int]] = None
        self.bg: Optional[Tuple[int, int, int]] = None
        self.bold = False
        self.dim = False
        self.italic = False
        self.underline = False
        self.reverse = False
        self.strike = False

        self.decoder = codecs.getincrementaldecoder("utf-8")("replace")
        self.state = "NORMAL"
        self.csi_buf = ""
        self.osc_esc = False

    @property
    def grid(self) -> List[List[Cell]]:
        return self.alt_grid if self.use_alt else self.main_grid

    def reset_attrs(self):
        self.fg = None
        self.bg = None
        self.bold = False
        self.dim = False
        self.italic = False
        self.underline = False
        self.reverse = False
        self.strike = False

    def blank_cell(self) -> Cell:
        return Cell(" ")

    def scroll_up(self, n: int = 1):
        g = self.grid
        for _ in range(n):
            g.pop(0)
            g.append([self.blank_cell() for _ in range(self.cols)])

    def newline(self):
        if self.cy + 1 >= self.rows:
            self.scroll_up(1)
        else:
            self.cy += 1

    def put_char(self, ch: str):
        w = wcwidth(ch)
        if w < 0:
            return
        if w == 0:
            return
        if self.cx >= self.cols:
            self.cx = 0
            self.newline()
        if w == 2 and self.cx + 1 >= self.cols:
            self.cx = 0
            self.newline()

        cell = self.grid[self.cy][self.cx]
        cell.ch = ch
        cell.fg = self.fg
        cell.bg = self.bg
        cell.bold = self.bold
        cell.dim = self.dim
        cell.italic = self.italic
        cell.underline = self.underline
        cell.reverse = self.reverse
        cell.strike = self.strike
        cell.wide_cont = False
        self.cx += 1

        if w == 2 and self.cx < self.cols:
            cont = self.grid[self.cy][self.cx]
            cont.ch = ""
            cont.fg = self.fg
            cont.bg = self.bg
            cont.wide_cont = True
            self.cx += 1

    def apply_sgr(self, params: List[int]):
        if not params:
            self.reset_attrs()
            return
        i = 0
        while i < len(params):
            p = params[i]
            if p == 0:
                self.reset_attrs()
            elif p == 1:
                self.bold = True
            elif p == 2:
                self.dim = True
            elif p == 3:
                self.italic = True
            elif p == 4:
                self.underline = True
            elif p == 7:
                self.reverse = True
            elif p == 9:
                self.strike = True
            elif p == 22:
                self.bold = False
                self.dim = False
            elif p == 23:
                self.italic = False
            elif p == 24:
                self.underline = False
            elif p == 27:
                self.reverse = False
            elif p == 29:
                self.strike = False
            elif 30 <= p <= 37:
                self.fg = ANSI_16[p - 30]
            elif p == 39:
                self.fg = None
            elif 40 <= p <= 47:
                self.bg = ANSI_16[p - 40]
            elif p == 49:
                self.bg = None
            elif 90 <= p <= 97:
                self.fg = ANSI_16[8 + (p - 90)]
            elif 100 <= p <= 107:
                self.bg = ANSI_16[8 + (p - 100)]
            elif p in (38, 48) and i + 1 < len(params):
                is_fg = p == 38
                mode = params[i + 1]
                if mode == 5 and i + 2 < len(params):
                    c = ansi256_to_rgb(max(0, min(255, params[i + 2])))
                    if is_fg:
                        self.fg = c
                    else:
                        self.bg = c
                    i += 2
                elif mode == 2 and i + 4 < len(params):
                    r = max(0, min(255, params[i + 2]))
                    g = max(0, min(255, params[i + 3]))
                    b = max(0, min(255, params[i + 4]))
                    if is_fg:
                        self.fg = (r, g, b)
                    else:
                        self.bg = (r, g, b)
                    i += 4
            i += 1

    def handle_csi(self, seq: str, final: str):
        private = ""
        body = seq
        if body and body[0] in ("?", ">", "="):
            private = body[0]
            body = body[1:]
        # Strip intermediate bytes (e.g. space in DECSCUSR `\x1b[1 q`)
        body_clean = body.rstrip(" !\"#$%&'()*+,-./")
        parts = body_clean.split(";") if body_clean else []
        params = [int(x) if x.isdigit() else 0 for x in parts]

        if private == "?":
            if final in ("h", "l"):
                enable = final == "h"
                for p in params:
                    if p in (1049, 47, 1047):
                        self.use_alt = enable
                        if enable:
                            self.alt_grid = [[Cell() for _ in range(self.cols)] for _ in range(self.rows)]
                            self.cx = 0
                            self.cy = 0
            return

        if " " in body:
            return

        p0 = params[0] if params else 0
        if final in ("H", "f"):
            row = (params[0] if len(params) >= 1 and params[0] > 0 else 1) - 1
            col = (params[1] if len(params) >= 2 and params[1] > 0 else 1) - 1
            self.cy = max(0, min(self.rows - 1, row))
            self.cx = max(0, min(self.cols - 1, col))
        elif final == "A":
            self.cy = max(0, self.cy - max(1, p0))
        elif final == "B":
            self.cy = min(self.rows - 1, self.cy + max(1, p0))
        elif final == "C":
            self.cx = min(self.cols - 1, self.cx + max(1, p0))
        elif final == "D":
            self.cx = max(0, self.cx - max(1, p0))
        elif final == "E":
            self.cy = min(self.rows - 1, self.cy + max(1, p0))
            self.cx = 0
        elif final == "F":
            self.cy = max(0, self.cy - max(1, p0))
            self.cx = 0
        elif final == "G":
            self.cx = max(0, min(self.cols - 1, max(1, p0) - 1))
        elif final == "J":
            g = self.grid
            if p0 == 0:
                for x in range(self.cx, self.cols):
                    g[self.cy][x] = self.blank_cell()
                for y in range(self.cy + 1, self.rows):
                    g[y] = [self.blank_cell() for _ in range(self.cols)]
            elif p0 == 1:
                for y in range(0, self.cy):
                    g[y] = [self.blank_cell() for _ in range(self.cols)]
                for x in range(0, min(self.cols, self.cx + 1)):
                    g[self.cy][x] = self.blank_cell()
            elif p0 in (2, 3):
                for y in range(self.rows):
                    g[y] = [self.blank_cell() for _ in range(self.cols)]
        elif final == "K":
            g = self.grid
            if p0 == 0:
                for x in range(self.cx, self.cols):
                    g[self.cy][x] = self.blank_cell()
            elif p0 == 1:
                for x in range(0, min(self.cols, self.cx + 1)):
                    g[self.cy][x] = self.blank_cell()
            elif p0 == 2:
                g[self.cy] = [self.blank_cell() for _ in range(self.cols)]
        elif final == "L":
            n = max(1, p0)
            g = self.grid
            for _ in range(n):
                if self.cy < self.rows:
                    g.pop()
                    g.insert(self.cy, [self.blank_cell() for _ in range(self.cols)])
        elif final == "M":
            n = max(1, p0)
            g = self.grid
            for _ in range(n):
                if self.cy < self.rows:
                    g.pop(self.cy)
                    g.append([self.blank_cell() for _ in range(self.cols)])
        elif final == "m":
            self.apply_sgr(params)
        elif final == "s":
            self.saved_cursor = (self.cx, self.cy)
        elif final == "u":
            self.cx, self.cy = self.saved_cursor

    def feed(self, data: bytes):
        text = self.decoder.decode(data, final=False)
        for ch in text:
            if self.state == "NORMAL":
                if ch == "\x1b":
                    self.state = "ESC"
                elif ch == "\r":
                    self.cx = 0
                elif ch == "\n":
                    self.newline()
                elif ch == "\b":
                    self.cx = max(0, self.cx - 1)
                elif ch == "\t":
                    self.cx = min(self.cols - 1, ((self.cx // 8) + 1) * 8)
                elif ord(ch) >= 32:
                    self.put_char(ch)
            elif self.state == "ESC":
                if ch == "[":
                    self.state = "CSI"
                    self.csi_buf = ""
                elif ch == "]":
                    self.state = "OSC"
                    self.osc_esc = False
                elif ch in ("(", ")", "*", "+"):
                    self.state = "CHARSET"
                else:
                    self.state = "NORMAL"
            elif self.state == "CHARSET":
                self.state = "NORMAL"
            elif self.state == "CSI":
                if 0x40 <= ord(ch) <= 0x7E:
                    self.handle_csi(self.csi_buf, ch)
                    self.state = "NORMAL"
                else:
                    self.csi_buf += ch
            elif self.state == "OSC":
                if self.osc_esc:
                    if ch == "\\":
                        self.state = "NORMAL"
                    else:
                        self.osc_esc = ch == "\x1b"
                elif ch == "\x07":
                    self.state = "NORMAL"
                elif ch == "\x1b":
                    self.osc_esc = True

    def snapshot(self) -> List[List[Cell]]:
        return [[c.clone() for c in row] for row in self.grid]


class TerminalRenderer:
    def __init__(self, font_size: int = 18):
        self.font_size = font_size
        font_dir = Path("/home/rs/.local/share/fonts")
        self.font_reg = ImageFont.truetype(str(font_dir / "JetBrainsMonoNerdFontMono-Regular.ttf"), font_size)
        self.font_bold = ImageFont.truetype(str(font_dir / "JetBrainsMonoNerdFontMono-Bold.ttf"), font_size)
        self.font_ital = ImageFont.truetype(str(font_dir / "JetBrainsMonoNerdFontMono-Italic.ttf"), font_size)
        self.font_bi = ImageFont.truetype(str(font_dir / "JetBrainsMonoNerdFontMono-BoldItalic.ttf"), font_size)
        self.font_title = ImageFont.truetype(str(font_dir / "JetBrainsMonoNerdFontMono-Medium.ttf"), 14)

        bbox = self.font_reg.getbbox("M")
        self.cell_w = max(10, int(round(self.font_reg.getlength("M"))))
        ascent, descent = self.font_reg.getmetrics()
        self.cell_h = ascent + descent + 3
        self.ascent = ascent

        self.pad_x = 18
        self.pad_y = 14
        self.titlebar_h = 34
        self.outer_pad = 12

        inner_w = COLS * self.cell_w + 2 * self.pad_x
        inner_h = self.titlebar_h + ROWS * self.cell_h + 2 * self.pad_y
        total_w = inner_w + 2 * self.outer_pad
        total_h = inner_h + 2 * self.outer_pad
        # Ensure even dimensions for H.264 yuv420p
        self.width = total_w + (total_w % 2)
        self.height = total_h + (total_h % 2)

    def _draw_box_or_block(self, draw: ImageDraw.ImageDraw, ch: str, x0: int, y0: int, fg: Tuple[int, int, int]) -> bool:
        x1 = x0 + self.cell_w
        y1 = y0 + self.cell_h
        xm = x0 + self.cell_w // 2
        ym = y0 + self.cell_h // 2
        lw = 2

        # Block elements (progress bars, gradients, shades)
        if ch == "█":
            draw.rectangle([x0, y0, x1 - 1, y1 - 1], fill=fg)
            return True
        if ch == "▌":
            draw.rectangle([x0, y0, xm - 1, y1 - 1], fill=fg)
            return True
        if ch == "▐":
            draw.rectangle([xm, y0, x1 - 1, y1 - 1], fill=fg)
            return True
        if ch == "▀":
            draw.rectangle([x0, y0, x1 - 1, ym - 1], fill=fg)
            return True
        if ch == "▄":
            draw.rectangle([x0, ym, x1 - 1, y1 - 1], fill=fg)
            return True
        if ch in ("░", "▒", "▓"):
            alpha = 0.25 if ch == "░" else (0.5 if ch == "▒" else 0.75)
            blended = tuple(int(BG_CANVAS[i] * (1 - alpha) + fg[i] * alpha) for i in range(3))
            draw.rectangle([x0, y0 + 2, x1 - 1, y1 - 3], fill=blended)
            return True

        # Box drawing
        if ch == "─":
            draw.line([(x0, ym), (x1, ym)], fill=fg, width=lw)
            return True
        if ch == "│":
            draw.line([(xm, y0), (xm, y1)], fill=fg, width=lw)
            return True
        if ch in ("┌", "╭"):
            draw.line([(xm, ym), (x1, ym)], fill=fg, width=lw)
            draw.line([(xm, ym), (xm, y1)], fill=fg, width=lw)
            return True
        if ch in ("┐", "╮"):
            draw.line([(x0, ym), (xm, ym)], fill=fg, width=lw)
            draw.line([(xm, ym), (xm, y1)], fill=fg, width=lw)
            return True
        if ch in ("└", "╰"):
            draw.line([(xm, y0), (xm, ym)], fill=fg, width=lw)
            draw.line([(xm, ym), (x1, ym)], fill=fg, width=lw)
            return True
        if ch in ("┘", "╯"):
            draw.line([(xm, y0), (xm, ym)], fill=fg, width=lw)
            draw.line([(x0, ym), (xm, ym)], fill=fg, width=lw)
            return True
        if ch == "├":
            draw.line([(xm, y0), (xm, y1)], fill=fg, width=lw)
            draw.line([(xm, ym), (x1, ym)], fill=fg, width=lw)
            return True
        if ch == "┤":
            draw.line([(xm, y0), (xm, y1)], fill=fg, width=lw)
            draw.line([(x0, ym), (xm, ym)], fill=fg, width=lw)
            return True
        if ch == "┬":
            draw.line([(x0, ym), (x1, ym)], fill=fg, width=lw)
            draw.line([(xm, ym), (xm, y1)], fill=fg, width=lw)
            return True
        if ch == "┴":
            draw.line([(x0, ym), (x1, ym)], fill=fg, width=lw)
            draw.line([(xm, y0), (xm, ym)], fill=fg, width=lw)
            return True
        if ch == "┼":
            draw.line([(x0, ym), (x1, ym)], fill=fg, width=lw)
            draw.line([(xm, y0), (xm, y1)], fill=fg, width=lw)
            return True
        return False

    def render(self, grid: List[List[Cell]], title: str) -> Image.Image:
        img = Image.new("RGB", (self.width, self.height), BG_FRAME)
        draw = ImageDraw.Draw(img)

        wx0 = self.outer_pad
        wy0 = self.outer_pad
        wx1 = self.width - self.outer_pad - 1
        wy1 = self.height - self.outer_pad - 1

        # Terminal window frame
        draw.rounded_rectangle([wx0, wy0, wx1, wy1], radius=12, fill=BG_CANVAS, outline=BORDER_OUTER, width=1)
        # Titlebar
        draw.rounded_rectangle([wx0, wy0, wx1, wy0 + self.titlebar_h], radius=12, fill=BG_TITLEBAR)
        draw.rectangle([wx0, wy0 + self.titlebar_h - 12, wx1, wy0 + self.titlebar_h], fill=BG_TITLEBAR)
        draw.line([(wx0 + 1, wy0 + self.titlebar_h), (wx1 - 1, wy0 + self.titlebar_h)], fill=BORDER_OUTER, width=1)

        # Traffic lights
        cy = wy0 + self.titlebar_h // 2
        for i, col in enumerate(((243, 139, 168), (249, 226, 175), (166, 227, 161))):
            cx = wx0 + 20 + i * 20
            draw.ellipse([cx - 6, cy - 6, cx + 6, cy + 6], fill=col)

        # Title text centered
        tw = draw.textlength(title, font=self.font_title)
        draw.text(((self.width - tw) / 2, wy0 + 8), title, font=self.font_title, fill=(166, 173, 200))

        ox = wx0 + self.pad_x
        oy = wy0 + self.titlebar_h + self.pad_y

        for r, row in enumerate(grid):
            y0 = oy + r * self.cell_h
            for c, cell in enumerate(row):
                if cell.wide_cont:
                    continue
                x0 = ox + c * self.cell_w

                fg = cell.fg if cell.fg is not None else FG_DEFAULT
                bg = cell.bg
                if cell.reverse:
                    fg, bg = (bg if bg is not None else BG_CANVAS), fg
                if cell.dim and cell.fg is not None:
                    fg = tuple(max(40, int(v * 0.65)) for v in fg)

                if bg is not None:
                    span = 2 if (c + 1 < COLS and row[c + 1].wide_cont) else 1
                    draw.rectangle([x0, y0, x0 + span * self.cell_w - 1, y0 + self.cell_h - 1], fill=bg)

                ch = cell.ch
                if ch and ch != " ":
                    if not self._draw_box_or_block(draw, ch, x0, y0, fg):
                        font = (
                            self.font_bi if (cell.bold and cell.italic)
                            else self.font_bold if cell.bold
                            else self.font_ital if cell.italic
                            else self.font_reg
                        )
                        draw.text((x0, y0 + 1), ch, font=font, fill=fg)

                if cell.underline:
                    draw.line([(x0, y0 + self.cell_h - 2), (x0 + self.cell_w - 1, y0 + self.cell_h - 2)], fill=fg, width=1)
                if cell.strike:
                    ym = y0 + self.cell_h // 2
                    draw.line([(x0, ym), (x0 + self.cell_w - 1, ym)], fill=fg, width=1)

        return img


def run_pty_session(cmd: List[str], script: List[Tuple[float, Optional[bytes]]], capture_interval: float = 0.08) -> List[List[List[Cell]]]:
    """Run `cmd` in a 100x30 PTY, execute timed inputs, and return captured grid snapshots."""
    master_fd, slave_fd = pty.openpty()
    winsize = struct.pack("HHHH", ROWS, COLS, 0, 0)
    fcntl.ioctl(slave_fd, termios.TIOCSWINSZ, winsize)

    env = os.environ.copy()
    env["TERM"] = "xterm-256color"
    env["COLORTERM"] = "truecolor"
    env["COLUMNS"] = str(COLS)
    env["LINES"] = str(ROWS)

    proc = subprocess.Popen(
        cmd,
        stdin=slave_fd,
        stdout=slave_fd,
        stderr=slave_fd,
        env=env,
        cwd=str(ROOT),
        preexec_fn=os.setsid,
        close_fds=True,
    )
    os.close(slave_fd)

    emu = TerminalEmulator(COLS, ROWS)
    frames: List[List[List[Cell]]] = []

    def drain(timeout: float):
        end = time.monotonic() + timeout
        while True:
            rem = end - time.monotonic()
            if rem <= 0:
                break
            r, _, _ = select.select([master_fd], [], [], min(rem, 0.03))
            if r:
                try:
                    data = os.read(master_fd, 65536)
                    if not data:
                        break
                    emu.feed(data)
                except OSError:
                    break
            elif proc.poll() is not None:
                break

    for delay, payload in script:
        # Capture smooth frames during wait
        elapsed = 0.0
        while elapsed < delay:
            step = min(capture_interval, delay - elapsed)
            drain(step)
            frames.append(emu.snapshot())
            elapsed += step
        if payload is not None:
            try:
                os.write(master_fd, payload)
            except OSError:
                pass
            drain(0.05)
            frames.append(emu.snapshot())

    # Drain any remaining output briefly, then cleanly terminate if still alive
    drain(0.1)
    if proc.poll() is None:
        try:
            os.killpg(os.getpgid(proc.pid), signal.SIGTERM)
        except OSError:
            pass
        try:
            proc.wait(timeout=1.5)
        except subprocess.TimeoutExpired:
            try:
                os.killpg(os.getpgid(proc.pid), signal.SIGKILL)
            except OSError:
                pass
    os.close(master_fd)
    return frames


def encode_media(frames: List[List[List[Cell]]], renderer: TerminalRenderer, title: str, stem: str, fps: int = 12, keyframe_idx: Optional[int] = None):
    tmp_dir = ASSETS / f".frames_{stem}"
    tmp_dir.mkdir(parents=True, exist_ok=True)
    for old in tmp_dir.glob("*.png"):
        old.unlink()

    for i, grid in enumerate(frames):
        img = renderer.render(grid, title)
        img.save(tmp_dir / f"frame_{i:04d}.png")

    kf = keyframe_idx if keyframe_idx is not None else len(frames) // 2
    kf = max(0, min(len(frames) - 1, kf))
    (ASSETS / f"{stem}.png").write_bytes((tmp_dir / f"frame_{kf:04d}.png").read_bytes())

    pattern = str(tmp_dir / "frame_%04d.png")
    palette = str(tmp_dir / "palette.png")
    gif_out = str(ASSETS / f"{stem}.gif")
    mp4_out = str(ASSETS / f"{stem}.mp4")

    subprocess.run(
        ["ffmpeg", "-y", "-framerate", str(fps), "-i", pattern, "-vf", "palettegen=stats_mode=diff", palette],
        check=True, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL,
    )
    subprocess.run(
        [
            "ffmpeg", "-y", "-framerate", str(fps), "-i", pattern, "-i", palette,
            "-lavfi", "paletteuse=dither=bayer:bayer_scale=5:diff_mode=rectangle",
            gif_out,
        ],
        check=True, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL,
    )
    subprocess.run(
        [
            "ffmpeg", "-y", "-framerate", str(fps), "-i", pattern,
            "-c:v", "libx264", "-pix_fmt", "yuv420p", "-crf", "20", "-movflags", "+faststart",
            mp4_out,
        ],
        check=True, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL,
    )

    for f in tmp_dir.glob("*.png"):
        f.unlink()
    tmp_dir.rmdir()


def capture_static(cmd: List[str], renderer: TerminalRenderer, title: str, out_png: Path, wait_s: float = 0.6, send_q: bool = False):
    script = [(wait_s, None)]
    frames = run_pty_session(cmd, script, capture_interval=wait_s)
    img = renderer.render(frames[-1], title)
    img.save(out_png)


def main():
    ASSETS.mkdir(parents=True, exist_ok=True)
    renderer = TerminalRenderer(font_size=18)

    print("1/5 Recording lipgloss_gallery...")
    capture_static(
        [str(TARGET_RELEASE / "examples" / "lipgloss_gallery")],
        renderer,
        "cargo run --example lipgloss_gallery",
        ASSETS / "lipgloss_gallery.png",
        wait_s=0.4,
    )

    print("2/5 Recording ops_dashboard...")
    ops_frames = run_pty_session(
        [str(TARGET_RELEASE / "examples" / "ops_dashboard")],
        [
            (0.9, b"j"),
            (0.5, b"j"),
            (0.4, b"r"),     # trigger rolling restart on search-index
            (1.3, b"/"),     # open filter
            (0.3, b"api"),   # type filter
            (0.8, b"\x1b"),  # exit filter input
            (0.6, b"c"),     # clear filter
            (0.9, None),     # watch rollout complete
        ],
        capture_interval=0.08,
    )
    encode_media(ops_frames, renderer, "cargo run --example ops_dashboard", "ops_dashboard", fps=12, keyframe_idx=int(len(ops_frames) * 0.45))

    print("3/5 Recording project_wizard...")
    wizard_frames = run_pty_session(
        [str(TARGET_RELEASE / "examples" / "project_wizard")],
        [
            (0.5, b"nebula-tui"),
            (0.5, b"\r"),       # advance to Select template
            (0.4, b"j"),        # move to Markdown Reader
            (0.4, b"\r"),       # advance to Group 2 MultiSelect
            (0.4, b"x"),        # toggle lipgloss-rs
            (0.25, b"j"),
            (0.25, b"x"),       # toggle bubbletea-rs
            (0.25, b"j"),
            (0.25, b"x"),       # toggle bubbles-rs
            (0.4, b"\r"),       # advance to Confirm Nix Flake
            (0.5, b"\r"),       # submit -> Glamour TokyoNight summary!
            (1.6, None),        # hold on rendered summary
        ],
        capture_interval=0.08,
    )
    encode_media(wizard_frames, renderer, "cargo run --example project_wizard", "project_wizard", fps=12, keyframe_idx=len(wizard_frames) - 3)

    print("4/5 Recording markdown_studio...")
    studio_frames = run_pty_session(
        [str(TARGET_RELEASE / "examples" / "markdown_studio")],
        [
            (0.7, b"j"),        # select Syntax Highlighting
            (0.9, b"t"),        # cycle theme -> TokyoNight
            (0.8, b"j"),        # select Tables & Checklists
            (0.9, b"t"),        # cycle theme -> Dark
            (0.6, b"j"),        # select Live Scratchpad
            (0.5, b"e"),        # open textarea editor
            (0.4, b"\x1b[B\x1b[B\x1b[B\x1b[B\x1b[B\r- Built with **charm-rs**!"),
            (1.1, b"\x1b"),     # exit editor
            (0.7, None),
        ],
        capture_interval=0.08,
    )
    encode_media(studio_frames, renderer, "cargo run --example markdown_studio", "markdown_studio", fps=12, keyframe_idx=12)

    print("5/5 Recording glow-rs TUI...")
    glow_bin = TARGET_RELEASE / "glow"
    glow_frames = run_pty_session(
        [str(glow_bin), "--tui", "-s", "dracula", str(ROOT / "tests" / "all-elements.md")],
        [
            (0.8, None),
        ],
        capture_interval=0.1,
    )
    # If all-elements.md opened directly or directory browser opened, render cleanly
    renderer.render(glow_frames[-1], "glow --tui -s dracula tests/all-elements.md").save(ASSETS / "glow_tui.png")

    print("Done! Generated assets:")
    for p in sorted(ASSETS.iterdir()):
        if p.is_file():
            print(f"  {p.name:24s} {p.stat().st_size / 1024:7.1f} KiB")


if __name__ == "__main__":
    main()
