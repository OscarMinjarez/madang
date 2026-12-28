# touch-shell

English · [Español](README.es.md) · [한국어](README.ko.md)

A touch environment for any device that has a terminal, whatever its size. Terminal programs are opened, changed and closed
with a finger, the mouse or the keyboard. The name is provisional.

```
git clone https://github.com/OscarMinjarez/touch-shell
cd touch-shell
cargo run
```

| Button | Key | What it does |
|---|---|---|
| ◁ Back | Alt+Q | To where you were. The program stays open |
| ○ Home | Alt+W | What can be opened. The ones with ● already are |
| □ Recent | Alt+E | What is open, in small. Throw a card to a side, or touch its ✕, to close it |
| Upper bar | Alt+R | Touch it or pull it down: brightness, do not disturb and notifications |

- At home and in the recent ones, the arrows and Enter also work. `N`, or the right button, opens another of the same.
- Dragging, or the wheel, goes through what a program wrote before.
- **Exit** is the last card at home. If something is open, it asks to be touched again.

## Keyboard on the screen

Touching a program brings it, until a real key is pressed. In **Settings** it can also be always or never.
Shift, Ctrl and Alt are for the next key; touching one twice locks it. ◁ hides it. Programs that use the mouse do not
bring it by themselves.

## Notifications

Any program can send them: with the bell, with the sequences `OSC 9` and `OSC 777`, or with

```
touch-shell notify Build "it is ready"
```

They are kept in the panel if that program is not the one being seen. Touching one opens its program; throwing it to a side
removes it. Those of the system or of other apps are not included.

## Settings

Brightness, on-screen keyboard, do not disturb and language. The brightness works on laptops, on monitors that accept it (DDC/CI)
and on Linux devices with `/sys/class/backlight`; not on macOS. The rest is kept in `settings.conf`, next to `apps.conf`.

## Full screen

Programs that are made for it, like Jogakbo, open without bars. The bars come with a finger from the edges, and go away by themselves:

| From | It brings |
|---|---|
| Below, up | The buttons |
| Above, down | The upper bar; further down, the panel |
| A side, inwards | Nothing: it goes back |

## On a device without a desktop

On a Linux tablet, phone or board, `touch-shell screen` draws directly on the screen (`/dev/fb0`) and reads its touch screen. The
settings then also have the size of the letters and when the screen turns off; the first touch only wakes it. While it is off, the programs that fill the screen are
paused; a command that is working in a terminal goes on. `rotation = 1` in
`settings.conf` turns it: 0 normal, 1 right, 2 upside down, 3 left.

Programs can also show images there, in the sixel format. A `touch-shell` that is inside another terminal does not have them.

To open it as a service, copy the program to `/usr/local/bin` and `scripts/touch-shell@.service` to `/etc/systemd/system`, and:

```
systemctl start touch-shell@USER
```

Its programs run as that user. Nothing asks for a password on the screen: whoever holds the device can use it.

## Your own programs

One per line in `apps.conf`, in `%APPDATA%\touch-shell` on Windows or `~/.config/touch-shell` elsewhere:

```
Server = ssh me@server
Notes = nano "my notes.txt"
```

The language is that of the system: English, Spanish or Korean. `TOUCH_SHELL_LANG=es` chooses another.

## The code

| Folder | What it is |
|---|---|
| `src/catalog` | What can be opened |
| `src/program` | An open program: its terminal, its keys and its touches |
| `src/keyboard` | The keys on the screen |
| `src/device` | Brightness and battery |
| `src/config` | What is chosen in the settings |
| `src/shell` | What is open, where the person is, and what each key and touch does |
| `src/pictures` | The images of the programs |
| `src/bare` | The screen and the touches of a device without a desktop |
| `src/ui` | How it looks |
| `src/lang` | The texts |

`cargo test` also opens the environment inside a terminal and touches it.

## Not yet

Volume and Wi-Fi, the notifications of the system, Korean on the on-screen keyboard and two programs side by
side.

## License

[MIT](LICENSE). The letters are DejaVu Sans Mono, with [their own](assets/fonts/LICENSE-DejaVu.txt).
