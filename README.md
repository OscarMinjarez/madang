# Madang

English · [Español](README.es.md) · [한국어](README.ko.md)

A touch environment for any device that has a terminal, whatever its size. Terminal programs are opened, changed and closed
with a finger, the mouse or the keyboard. A *madang* (마당) is the yard of a Korean house, where
all the rooms open.

![The panel, pulled down over a dock that fills the screen](docs/panel.png)

| ![What is open, in small](docs/recent.png) | ![A terminal with the keyboard on the screen](docs/terminal.png) | ![The Wi-Fi networks that are near](docs/wifi.png) |
|---|---|---|

On a tablet without a desktop, with made-up data. There are [more pictures](docs).

```
git clone https://github.com/OscarMinjarez/madang
cd madang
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
madang notify Build "it is ready"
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

On a Linux tablet, phone or board, `madang screen` draws directly on the screen (`/dev/fb0`) and reads its touch screen. The
settings then also have the size of the letters and when the screen turns off; the first touch only wakes it. While it is off, the programs that fill the screen are
paused; a command that is working in a terminal goes on. With Jogakbo open, the screen does
not go off: it only gets dimmer. `rotation = 1` in
`settings.conf` turns it: 0 normal, 1 right, 2 upside down, 3 left.

Programs can also show images there, in the sixel format. A `madang` that is inside another terminal does not have them.

To open it as a service, copy the program to `/usr/local/bin` and `scripts/madang@.service` to `/etc/systemd/system`, and:

```
systemctl start madang@USER
```

Its programs run as that user. Nothing asks for a password on the screen: whoever holds the device can use it.

The buttons on the side work as in a phone: the power button turns the screen off and on, and asks whether to turn the
device off if it is held; the others change the volume. The panel and the settings also have the volume, Wi-Fi and
Bluetooth: what is near, connecting with a password, disconnecting and forgetting. For that they use what the system has:

| What | Needs |
|---|---|
| Wi-Fi | NetworkManager, and the user in the group `netdev` |
| Bluetooth | BlueZ (`bluetoothctl`) |
| Volume | PipeWire with WirePlumber (`wpctl`), and the user in the group `audio` |
| Turning off, Wi-Fi without a password of the system | `scripts/60-madang.rules` in `/etc/polkit-1/rules.d` |

What the device does not have is not shown.

## Seeing that screen from another computer

```
ssh -t USER@DEVICE madang mirror
```

It shows what is on the screen of the device, live, and the mouse touches it as a finger would. `q` leaves. USER is the one that
`madang screen` runs as: nobody else can see it. It has real pixels in terminals with images (sixel), such as Windows
Terminal 1.22 or later, and colored blocks in the others. It shrinks to fit the window; with 128 columns and 41 rows of usual letters, 1280×800 is
seen whole. If the screen is off, it is seen dark, and a touch turns it on.

## Your own programs

One per line in `apps.conf`, in `%APPDATA%\madang` on Windows or `~/.config/madang` elsewhere:

```
Server = ssh me@server
Notes = nano "my notes.txt"
```

The language is that of the system: English, Spanish or Korean. `MADANG_LANG=es` chooses another.

## The code

| Folder | What it is |
|---|---|
| `src/catalog` | What can be opened |
| `src/program` | An open program: its terminal, its keys and its touches |
| `src/keyboard` | The keys on the screen |
| `src/device` | Brightness, volume, battery and turning off |
| `src/radio` | Wi-Fi and Bluetooth |
| `src/config` | What is chosen in the settings |
| `src/shell` | What is open, where the person is, and what each key and touch does |
| `src/pictures` | The images of the programs |
| `src/bare` | The screen and the touches of a device without a desktop |
| `src/mirror` | That screen, seen and touched from a terminal |
| `src/ui` | How it looks |
| `src/lang` | The texts |

`cargo test` also opens the environment inside a terminal and touches it.

## Not yet

The notifications of the system, Korean on the on-screen keyboard and two programs side by
side.

## License

[MIT](LICENSE). The letters are DejaVu Sans Mono, with [their own](assets/fonts/LICENSE-DejaVu.txt).
