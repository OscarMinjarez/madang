# Madang

[English](README.md) · Español · [한국어](README.ko.md)

Un entorno táctil para cualquier aparato que tenga una terminal, sea del tamaño que sea. Los programas de terminal se abren, se
cambian y se cierran con el dedo, el ratón o el teclado. Un *madang* (마당) es el patio de la casa coreana, al
que dan todos los cuartos.

![El panel, deslizado encima de un dock que llena la pantalla](docs/panel.png)

| ![Lo que está abierto, en pequeño](docs/recent.png) | ![Una terminal con el teclado en pantalla](docs/terminal.png) | ![Las redes Wi-Fi cercanas](docs/wifi.png) |
|---|---|---|

En una tablet sin escritorio, con datos inventados. Hay [más imágenes](docs).

```
git clone https://github.com/OscarMinjarez/madang
cd madang
cargo run
```

| Botón | Tecla | Qué hace |
|---|---|---|
| ◁ Atrás | Alt+Q | Vuelve a donde estabas. El programa sigue abierto |
| ○ Inicio | Alt+W | Lo que se puede abrir. Los que tienen ● ya lo están |
| □ Recientes | Alt+E | Lo que está abierto, en pequeño. Desliza una tarjeta a un lado, o toca su ✕, para cerrarla |
| Barra de arriba | Alt+R | Tócala o jálala hacia abajo: brillo, no molestar y notificaciones |

- En el inicio y en recientes también sirven las flechas y Enter. `N`, o el botón derecho, abre otro igual.
- Arrastrar, o la rueda, recorre lo que el programa escribió antes.
- **Salir** es la última tarjeta del inicio. Si hay algo abierto, pide que la toques otra vez.

## Teclado en pantalla

Sale al tocar un programa, hasta que se presiona una tecla real. En **Ajustes** también puede salir siempre o nunca. Shift, Ctrl y Alt valen para la siguiente tecla; tocar una dos veces la deja fija. ´ pone el
acento a la siguiente vocal. ◁ lo esconde. Los programas que usan el ratón no lo sacan solos.

## Notificaciones

Cualquier programa puede mandarlas: con la campana, con las secuencias `OSC 9` y `OSC 777`, o con

```
madang notify Compilación "ya está lista"
```

Se guardan en el panel si ese programa no es el que se está viendo. Tocar una abre su programa; deslizarla a un lado la quita. No
incluyen las del sistema ni las de otras aplicaciones.

## Ajustes

Brillo, teclado en pantalla, no molestar e idioma. El brillo funciona en portátiles, en monitores que lo aceptan (DDC/CI) y en
aparatos Linux con `/sys/class/backlight`; en macOS no. Lo demás se guarda en `settings.conf`, junto a `apps.conf`.

## Pantalla completa

Los programas hechos para eso, como Jogakbo, se abren sin barras. Las barras salen con un dedo desde los bordes, y se van solas:

| Desde | Sale |
|---|---|
| Abajo, hacia arriba | Los botones |
| Arriba, hacia abajo | La barra de arriba; más abajo, el panel |
| Un lado, hacia adentro | Nada: vuelve atrás |

## En un aparato sin escritorio

En una tablet, un teléfono o una placa con Linux, `madang screen` dibuja directamente en la pantalla (`/dev/fb0`) y lee su
táctil. Los ajustes tienen entonces también el tamaño de la letra y cuándo se apaga la pantalla; el primer toque solo la despierta. Mientras está apagada, los
programas que ocupan toda la pantalla se pausan; un comando que trabaja en una terminal sigue. Con Jogakbo abierto la pantalla no se apaga:
solo baja su brillo. `rotation = 1` en `settings.conf` la gira: 0 normal, 1 derecha, 2 al revés, 3 izquierda.

Ahí los programas también pueden mostrar imágenes, en el formato sixel. Un `madang` dentro de otra terminal no las tiene.

Para abrirlo como servicio, copia el programa a `/usr/local/bin` y `scripts/madang@.service` a `/etc/systemd/system`, y:

```
systemctl start madang@USUARIO
```

Sus programas corren como ese usuario. En la pantalla nada pide contraseña: quien tenga el aparato en la mano puede usarlo.

Los botones de los lados funcionan como en un teléfono: el de encendido apaga y prende la pantalla, y si se deja presionado
pregunta si apagar el aparato; los otros cambian el volumen. El panel y los ajustes también tienen el volumen, el Wi-Fi y el
Bluetooth: lo que hay cerca, conectar con contraseña, desconectar y olvidar. Para eso usan lo que tiene el sistema:

| Qué | Necesita |
|---|---|
| Wi-Fi | NetworkManager, y el usuario en el grupo `netdev` |
| Bluetooth | BlueZ (`bluetoothctl`) |
| Volumen | PipeWire con WirePlumber (`wpctl`), y el usuario en el grupo `audio` |
| Apagar, y el Wi-Fi sin contraseña del sistema | `scripts/60-madang.rules` en `/etc/polkit-1/rules.d` |

Lo que el aparato no tiene no se muestra.

## Ver esa pantalla desde otra computadora

```
ssh -t USUARIO@APARATO madang mirror
```

Muestra en vivo lo que hay en la pantalla del aparato, y el mouse la toca como un dedo. Se sale con `q`. USUARIO es el que usa
`madang screen`: nadie más puede verla. Tiene pixeles reales en las terminales con imágenes (sixel), como Windows Terminal 1.22 o
posterior, y bloques de colores en las demás. Se encoge para caber en la ventana; con 128 columnas y 41 filas de letra normal, 1280×800 se
ve completa. Si la pantalla está apagada se ve oscura, y un toque la enciende.

## Tus propios programas

Uno por línea en `apps.conf`, en `%APPDATA%\madang` en Windows o `~/.config/madang` en los demás:

```
Servidor = ssh yo@servidor
Notas = nano "mis notas.txt"
```

El idioma es el del sistema: inglés, español o coreano. `MADANG_LANG=en` elige otro.

## El código

| Carpeta | Qué es |
|---|---|
| `src/catalog` | Lo que se puede abrir |
| `src/program` | Un programa abierto: su terminal, sus teclas y sus toques |
| `src/keyboard` | Las teclas de la pantalla |
| `src/device` | El brillo, el volumen, la batería y el apagado |
| `src/radio` | El Wi-Fi y el Bluetooth |
| `src/config` | Lo que se elige en los ajustes |
| `src/shell` | Qué está abierto, dónde está la persona y qué hace cada tecla y cada toque |
| `src/pictures` | Las imágenes de los programas |
| `src/bare` | La pantalla y el táctil de un aparato sin escritorio |
| `src/mirror` | Esa pantalla, vista y tocada desde una terminal |
| `src/ui` | Cómo se ve |
| `src/lang` | Los textos |

`cargo test` también abre el entorno dentro de una terminal y lo toca.

## Todavía no

Las notificaciones del sistema, coreano en el teclado en pantalla y dos programas juntos.

## Licencia

[MIT](LICENSE). Las letras son DejaVu Sans Mono, con [la suya](assets/fonts/LICENSE-DejaVu.txt).
