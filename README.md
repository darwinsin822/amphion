# Amphion 🎵

[![Descargar Amphion .deb](https://img.shields.io/badge/Descargar%20Amphion-v0.7.15%20.deb%20(Linux%20Mint%20%2F%20Ubuntu)-1DB954?style=for-the-badge&logo=linux&logoColor=white)](https://github.com/darwinsin822/amphion/releases/latest/download/amphion_0.7.15_amd64.deb)
[![Última Versión](https://img.shields.io/github/v/release/darwinsin822/amphion?style=for-the-badge&color=1ed760)](https://github.com/darwinsin822/amphion/releases/latest)

> 🚀 **¿Quieres instalar Amphion en tu equipo?**  
> 👉 **[Descargar instalador directo (.deb v0.7.15)](https://github.com/darwinsin822/amphion/releases/latest/download/amphion_0.7.15_amd64.deb)** *(1.5 MB — compatible con Linux Mint, Ubuntu y Debian)*

---

> **Streaming puro de Spotify sobre el Web Player oficial, con interfaz Premium inyectada, descargador SpotDown Multi-Servicio y Reproductor de Música Local con Detección Automática de Carpetas, para Linux Mint Cinnamon**

Amphion es un lanzador nativo en **Rust** que abre el Web Player oficial de Spotify en una ventana de aplicación y le inyecta una capa de interfaz Premium vía Chrome DevTools Protocol (CDP). No hay servidor local, no hay panel duplicado y no se almacenan credenciales.

---

## 🏛️ El Mito y la Aplicación

| 🖥️ Captura de Amphion (Linux Mint) | ⚡ Anfión: Dios y Músico de la Lira Divina |
| :---: | :---: |
| ![Amphion Screenshot](assets/amphion_screenshot.png) | ![Anfión](assets/amphion_god.jpg) |

> *En la mitología griega, **Anfión** (hijo de Zeus y Antíope) recibió de Hermes una lira de oro. Su música era tan virtuosa y celestial que las piedras y bloques de mármol cobraban vida y levitaban al son de sus melodías para edificar las monumentales murallas de Tebas. Este reproductor adopta su nombre como símbolo de armonía, agilidad y pureza acústica.*

---

## Características

* 🚀 **Un solo binario nativo:** sin Electron, sin servidor HTTP local y sin procesos auxiliares.
* 🎧 **Base 100% Spotify Web Player:** la reproducción, la biblioteca y el catálogo son los oficiales de `open.spotify.com`.
* 🎵 **Reproductor de Música Local / Descargada (Estética Spotify · v0.7.15):**
  * 📁 **Detección Automática y Vista por Carpetas:** escaneo recursivo de directorios de música (`~/Música`, subcarpetas y `~/Descargas/Spotify`), selector de carpetas en mosaico responsive o lista vertical, conteo de pistas y reproducción por carpeta.
  * 💾 **Biblioteca Persistente:** la carpeta elegida se recuerda entre sesiones; Amphion la reescanea sola al arrancar (con el permiso de Chrome recordado) y al volver a la ventana detecta descargas nuevas sin volver a añadirlas.
  * 🍎 **Estética Apple Music Dark:** superficies carbón con acento coral, carátulas protagonistas, controles refinados y una biblioteca legible centrada en títulos y artistas.
  * 🔇 **Exclusividad de Audio:** al reproducir una canción local, Spotify se pausa por servicio, por el botón nativo y por su elemento de audio; una vigilancia evita que el streaming se reanude y vuelva a sonar encima.
  * 🔄 **Botón de Recargar Canciones Nuevas:** escanea de nuevo la carpeta seleccionada en un clic, detecta descargas recientes y las añade a la biblioteca sin duplicar.
  * 🔍 **Buscador en Tiempo Real:** filtra canciones por título, artista o subcarpeta al instante.
  * 🏷️ **Etiquetas de Subcarpetas:** identifica qué álbum o subcarpeta pertenece cada pista.
  * ⌨️ **Acceso Rápido:** botón directo en la barra superior (`Música Local`), tarjeta en Ajustes o atajo global **`Alt + L`**.
  * 🎧 **Formatos Soportados:** `.mp3`, `.flac`, `.wav`, `.ogg`, `.m4a`, `.opus` y `.wma`.
  * 🎛️ **Controles Completos:** Play/Pausa, Shuffle, Repetición (Off / Todas / Una sola pista), volumen con silenciador y barra de progreso interactiva.
  * 🖼️ **Carátulas Reales:** lee el arte incrustado (ID3/FLAC/MP4/OGG/WMA) y usa `cover/front/folder` de la carpeta como respaldo; la portada y las tarjetas muestran la imagen real o una cubierta generada.
  * ▶️ **Botón principal moderno:** gradiente verde con iconos SVG que alternan Play/Pausa, anillo de foco y micro-animación al pulsar.
  * ⚡ **Reproducción de baja latencia:** inicia la carga y reproducción inmediatamente, reintenta si Chromium aborta la primera solicitud y pausa Spotify para evitar que ambas fuentes se solapen.
  * 📂 **Drag & Drop Inteligente:** arrastra carpetas completas o canciones desde Nemo, Nautilus o Dolphin directamente al reproductor.
  * 📊 **Ecualizador Visual:** barras animadas en verde Spotify sobre la pista que está sonando.
  * 🪟 **Mini-player Persistente:** si minimizas o cierras la ventana del reproductor, sigue sonando en un widget flotante en la esquina inferior.
* ⬇️ **Descargador Multi-Servicio (SpotDown v2 · Estilo Sakukelly Linux):**
  * 🟢 **SpotDown**, 🔵 **SoundLoaders** y 🟣 **SpotMate** integrados con panel selector popup.
  * 🔴 **Badge dinámico pulsante** en el botón superior cuando se detecta una canción o playlist activa.
  * 💬 **Tooltip interactivo con vista previa** de la URL detectada al pasar el cursor.
  * ⌨️ **Atajo de teclado global `Alt + D`** para abrir el panel de descargas al instante.
  * 🖱️ **Menú contextual con clic derecho** en cada fila de las listas de canciones.
  * ✨ **Animación de confirmación** visual pos-clic (`✓ Listo`).
* ✨ **Capa Amphion:** barra de acciones de reproducción y modal de ajustes con datos reales inyectados sobre la interfaz original.
* 🎨 **Motor de temas:** 16 paletas (Spotify, AMOLED, Nord, Dracula, Catppuccin, Vallenato Gold, Cyberpunk, Synthwave, Vaporwave, Miami Vice, Lime Punch, Magma, Aurora, Bubblegum, Electric Blue, Tropical) aplicadas sobre las variables CSS del Web Player y recordadas entre sesiones.
* 🖼️ **Fondo personalizado:** elegí una imagen local, ajustá desenfoque y oscurecido; las superficies del reproductor se vuelven translúcidas para dejar ver el fondo.
* 🛡️ **Bloqueo de publicidad:** bloqueo de endpoints de anuncios por CDP más un guardián que silencia y salta los cortes de voz.
* 🚫 **Sin carteles Premium:** oculta las tarjetas y banners de suscripción que Spotify inserta en álbumes, playlists y la página de inicio, sin afectar la cabecera ni la lista de canciones.
* 🛡️ **Zero Credentials Storage:** el inicio de sesión ocurre en la página oficial de Spotify; Amphion no guarda contraseñas.
* 🔁 **Guardián CDP:** si Spotify recarga la SPA o se pierde el WebSocket, Amphion reconecta y reinyecta la interfaz automáticamente.
* 📦 **Paquete nativo `.deb`:** instalación con un clic e integración en el menú de Linux Mint.
* 🎨 **Icono e identidad Amphion:** lira musical original en coral y blanco; la ventana de Chrome se asocia al lanzador de Amphion en Cinnamon/Plank.

---

## 📦 Instalación en Linux Mint / Ubuntu

### Opción 1: Descarga e Instalación Fácil (Recomendada)
1. **[Descarga aquí el paquete `amphion_0.7.15_amd64.deb`](https://github.com/darwinsin822/amphion/releases/latest/download/amphion_0.7.15_amd64.deb)**.
2. Abre tu carpeta de **Descargas**, haz doble clic sobre el archivo descargado y presiona **«Instalar paquete»** (o con clic derecho > *Abrir con Instalador de paquetes GDebi*).
3. ¡Listo! Abre **Amphion** desde el menú de inicio de tu sistema.

#### O instala en 1 comando desde la terminal:
```bash
wget https://github.com/darwinsin822/amphion/releases/latest/download/amphion_0.7.15_amd64.deb
sudo apt install ./amphion_0.7.15_amd64.deb
```

### Opción 2: Compilar desde el código fuente
Requisitos: Rust (`cargo`), `build-essential` y Google Chrome o Chromium.
```bash
git clone https://github.com/darwinsin822/amphion.git
cd amphion
cargo build --release
./target/release/amphion
```

O para generar tu propio instalador `.deb`:
```bash
./scripts/build_deb.sh
```

Para abrir Spotify en segundo plano:
```bash
./target/release/amphion --daemon
```

---

## Licencia
MIT. Desarrollado por Darwin Pinargote Franco.
