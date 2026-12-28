# touch-shell

[English](README.md) · Español · [한국어](README.ko.md)

Un entorno táctil para cualquier aparato que tenga una terminal, sea del tamaño que sea. Los programas de terminal se abren, se
cambian y se cierran con el dedo, el ratón o el teclado. El nombre es provisional.

```
git clone https://github.com/OscarMinjarez/touch-shell
cd touch-shell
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
touch-shell notify Compilación "ya está lista"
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

En una tablet, un teléfono o una placa con Linux, `touch-shell screen` dibuja directamente en la pantalla (`/dev/fb0`) y lee su
táctil. Los ajustes tienen entonces también el tamaño de la letra y cuándo se apaga la pantalla; el primer toque solo la despierta. Mientras está apagada, los
programas que ocupan toda la pantalla se pausan; un comando que trabaja en una terminal sigue.
`rotation = 1` en `settings.conf` la gira: 0 normal, 1 derecha, 2 al revés, 3 izquierda.

Ahí los programas también pueden mostrar imágenes, en el formato sixel. Un `touch-shell` dentro de otra terminal no las tiene.

Para abrirlo como servicio, copia el programa a `/usr/local/bin` y `scripts/touch-shell@.service` a `/etc/systemd/system`, y:

```
systemctl start touch-shell@USUARIO
```

Sus programas corren como ese usuario. En la pantalla nada pide contraseña: quien tenga el aparato en la mano puede usarlo.

## Tus propios programas

Uno por línea en `apps.conf`, en `%APPDATA%\touch-shell` en Windows o `~/.config/touch-shell` en los demás:

```
Servidor = ssh yo@servidor
Notas = nano "mis notas.txt"
```

El idioma es el del sistema: inglés, español o coreano. `TOUCH_SHELL_LANG=en` elige otro.

## El código

| Carpeta | Qué es |
|---|---|
| `src/catalog` | Lo que se puede abrir |
| `src/program` | Un programa abierto: su terminal, sus teclas y sus toques |
| `src/keyboard` | Las teclas de la pantalla |
| `src/device` | El brillo y la batería |
| `src/config` | Lo que se elige en los ajustes |
| `src/shell` | Qué está abierto, dónde está la persona y qué hace cada tecla y cada toque |
| `src/pictures` | Las imágenes de los programas |
| `src/bare` | La pantalla y el táctil de un aparato sin escritorio |
| `src/ui` | Cómo se ve |
| `src/lang` | Los textos |

`cargo test` también abre el entorno dentro de una terminal y lo toca.

## Todavía no

Volumen y Wi-Fi, las notificaciones del sistema, coreano en el teclado en pantalla y dos programas juntos.

## Licencia

[MIT](LICENSE). Las letras son DejaVu Sans Mono, con [la suya](assets/fonts/LICENSE-DejaVu.txt).
