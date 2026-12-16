<div align="center">

<img src="docs/banner.png" alt="Burden Over: envía tus encuestas pendientes de Moodle ULatina en un solo paso" width="100%">

<br><br>

[![Release](https://img.shields.io/github/v/release/abrahandejesusaparicio-code/burden-over?style=for-the-badge&color=b4621f&labelColor=2d241e&label=versi%C3%B3n)](https://github.com/abrahandejesusaparicio-code/burden-over/releases/latest)
[![Descargas](https://img.shields.io/github/downloads/abrahandejesusaparicio-code/burden-over/total?style=for-the-badge&color=c0804f&labelColor=2d241e&label=descargas)](https://github.com/abrahandejesusaparicio-code/burden-over/releases)
[![Plataformas](https://img.shields.io/badge/Linux%20%7C%20Windows-6b8f5e?style=for-the-badge&labelColor=2d241e&label=plataformas)](#-instalación)
[![Licencia](https://img.shields.io/badge/MIT-4a3e36?style=for-the-badge&labelColor=2d241e&label=licencia)](LICENSE)

[![Rust](https://img.shields.io/badge/Rust-2024-b4621f?style=flat-square&logo=rust&logoColor=white)](https://www.rust-lang.org)
[![egui](https://img.shields.io/badge/egui-0.38-c0804f?style=flat-square)](https://github.com/emilk/egui)
[![Moodle](https://img.shields.io/badge/Moodle-API%20m%C3%B3vil-f98012?style=flat-square&logo=moodle&logoColor=white)](https://docs.moodle.org/dev/Web_service_API_functions)
![Sin instalador](https://img.shields.io/badge/un%20solo%20archivo-sin%20dependencias-7d7065?style=flat-square)

**[Descargar](#-instalación)** · **[Cómo funciona](#-cómo-funciona)** · **[Privacidad](#-privacidad)** · **[Compilar](#-compilar-desde-el-código)** · **[English](#-english)**

</div>

---

## ✨ ¿Qué es?

En Moodle ULatina, muchos módulos se quedan **bloqueados** hasta que respondes la encuesta
«Envíanos tu opinión» de la semana anterior. Con varias materias, eso son docenas de formularios
idénticos.

**Burden Over** entra con tu cuenta, busca en **todos tus cursos** las encuestas que aún no
has enviado y las responde con la calificación que elijas. Un botón, y los módulos se
desbloquean.

<div align="center">
<img src="docs/dashboard.png" alt="Panel con 12 encuestas pendientes" width="88%">
</div>

## 🚀 Características

| | |
|---|---|
| 🔎 **Busca en todos tus cursos** | Encuentra cada «Envíanos tu opinión» pendiente, sin abrir Moodle. |
| ⚡ **Un solo clic** | *Enviar N encuestas pendientes* las responde todas seguidas. |
| ⛓️ **Encuestas en cadena** | Si enviar una desbloquea la siguiente, la encuentra y la envía también, y al final verifica que no quede ninguna. |
| 🎚️ **Tú eliges la calificación** | Excelente, Muy bueno, Bueno, Satisfactorio o Puede mejorar, para todas o **por materia** (o deja una materia para responderla tú). |
| 🔐 **Recuerda tu sesión** | Entras una vez; si la sesión de Moodle expira, vuelve a entrar sola. |
| 🔗 **Ver en Moodle** | Cada encuesta enviada tiene su enlace, para comprobarla. |
| 🔄 **Se actualiza sola** | Cuando hay versión nueva, te muestra las novedades y con **Actualizar ahora** se descarga, se instala y se reinicia. |
| 📦 **Un solo archivo** | Sin instalar nada más. Al abrirlo se instala solo y crea sus accesos directos. |

<div align="center">
<img src="docs/done.png" alt="Encuestas enviadas y verificadas" width="88%">
</div>

## 📥 Instalación

> [!TIP]
> Descarga desde **[Releases](https://github.com/abrahandejesusaparicio-code/burden-over/releases/latest)** solo la primera vez. Desde la versión 1.1 la app avisa cuando hay una nueva: pulsa **Actualizar a la versión…** en la barra de arriba y se actualiza sola.

### 🪟 Windows

1. Descarga **`BurdenOver-Windows.exe`** de la [última versión](https://github.com/abrahandejesusaparicio-code/burden-over/releases/latest).
2. Ábrelo con doble clic.
3. Si aparece *«Windows protegió su PC»* (la app no está firmada): **Más información → Ejecutar de todas formas**.
4. Listo: queda en el **menú Inicio** y en el **escritorio** como *Burden Over*.

Se instala en `%LOCALAPPDATA%\Programs\Burden Over\` y aparece en *Configuración → Aplicaciones*, desde donde se puede desinstalar.

### 🐧 Linux

**Con la terminal:**

```bash
curl -LO https://github.com/abrahandejesusaparicio-code/burden-over/releases/latest/download/BurdenOver-Linux.zip
unzip BurdenOver-Linux.zip && ./BurdenOver
```

**O a mano:** descarga **`BurdenOver-Linux.zip`**, descomprímelo y abre `BurdenOver`.

La primera vez se copia a `~/.local/bin/burden-over` y crea su entrada en el **menú de aplicaciones**
(y en el escritorio, si tienes carpeta de escritorio). Funciona en Wayland y X11.

### 🔄 Actualizar

Al abrirse, la app pregunta a GitHub cuál es la última versión. Si hay una más nueva, aparece
**Nueva versión X** en la barra de arriba. Al pulsarlo ves las novedades y dos opciones:

- **Actualizar ahora**: la descarga, reemplaza la copia instalada y reinicia la app (sin la
  advertencia de Windows, porque no pasa por el navegador).
- **Más tarde**: la oculta hasta la próxima vez que abras la app.

También puedes buscar cuando quieras: menú de usuario → **Buscar actualizaciones** (ahí mismo
ves qué versión tienes). Si tienes una copia anterior a la 1.1, descarga la nueva a mano una vez y ábrela.

### 🗑️ Desinstalar

Menú de usuario (arriba a la derecha) → **Quitar de este equipo**. Borra la app, sus accesos
directos y tu sesión guardada. También: `burden-over --uninstall`.

## 🧭 Uso

<img src="docs/login.png" alt="Pantalla de inicio de sesión" width="46%" align="right">

1. **Entra** con tu ID de ULatina y tu contraseña (la misma de Moodle).
   Deja marcado **Recordar mis datos** y no tendrás que volver a escribirlos.
2. La app **busca** tus encuestas pendientes al abrirse.
3. Elige la **calificación** (o ajústala *Por materia*).
4. Pulsa **Enviar N encuestas pendientes**. Cuando termina, comprueba que no se haya desbloqueado ninguna más.

<br clear="right">

## ⚙️ Cómo funciona

Burden Over usa la misma **API de servicios web** que la app oficial de Moodle para móviles
(`moodle_mobile_app`), así que no simula clics ni depende del diseño de la página:

```
login/token.php                          → token de sesión
core_webservice_get_site_info            → quién eres
core_enrol_get_users_courses             → tus cursos
mod_feedback_get_feedbacks_by_courses    → las encuestas
mod_feedback_get_feedback_access_information / completion → cuáles faltan
mod_feedback_launch_feedback → get_page_items → process_page → enviarla
```

Tras cada ronda vuelve a buscar en las materias donde envió algo (con una pausa, porque Moodle a
veces tarda en desbloquear la siguiente) y luego en todos los cursos, antes de dar el trabajo por terminado.

## 🔐 Privacidad

- Solo habla con `moodle.ulatina.edu.pa` y, para buscar actualizaciones, con `github.com`. No hay servidores propios, ni analíticas, ni telemetría.
- Guarda sus datos en `~/.config/moodle-opinion-bot/` (Linux) o `%APPDATA%\moodle-opinion-bot\` (Windows):

| Archivo | Contenido |
|---|---|
| `token` | El token de sesión de Moodle. |
| `credentials` | Tu ID y contraseña, **solo si marcas «Recordar mis datos»**. En Windows va cifrado con DPAPI (solo tu cuenta de Windows puede leerlo); en Linux es un archivo legible únicamente por tu usuario (`0600`). |
| `history.json` | Las encuestas enviadas, para la lista de actividad. |

- **Cerrar sesión** borra el token y la contraseña guardada (conserva tu ID para la próxima vez).
- Si cambias tu contraseña de ULatina, la app nota que la guardada ya no sirve, la borra y te la pide.

## 🛠️ Compilar desde el código

Necesitas [Rust](https://rustup.rs) (edición 2024).

```bash
git clone https://github.com/abrahandejesusaparicio-code/burden-over.git
cd burden-over
cargo build --release              # → target/release/burden-over
cargo run --release -- --demo      # datos de prueba, sin tocar Moodle
```

**Windows desde Linux** (Arch/CachyOS):

```bash
rustup target add x86_64-pc-windows-gnu
sudo pacman -S mingw-w64-gcc
./package.sh                       # → dist/BurdenOver-Linux.zip y dist/BurdenOver-Windows.exe
```

### 🚀 Publicar una versión

Haz commit de tus cambios y ejecuta:

```bash
./release.sh 1.2.0 "Arreglé tal cosa" "Añadí tal otra"
```

Sube la versión en `Cargo.toml`, compila Linux y Windows, hace commit y tag, y publica el release
en GitHub con los dos archivos de descarga (el actualizador usa esos mismos). Cada frase es un punto de las
**novedades** que verán tus compañeros antes de actualizar. Las apps instaladas la verán la
próxima vez que se abran. El script se niega si hay cambios sin commit, si la versión ya existe o
no es mayor que la actual, o si falta algún archivo (por ejemplo, sin `mingw-w64-gcc`).

<details>
<summary><b>Variables para desarrollo</b></summary>

| Variable | Efecto |
|---|---|
| `--demo` | Datos de prueba, sin conexión. |
| `BO_DEMO_LOGIN=1` | En demo, empieza en la pantalla de inicio de sesión (contraseña «demo»). |
| `BO_SHOT=out.png BO_SHOT_AT=<s>` | Guarda una captura a los *s* segundos y cierra. |
| `BO_SIZE=WxH` | Tamaño de la ventana. |
| `BO_AUTOSEND=1` | En demo, pulsa *Enviar* automáticamente. |
| `BO_USER=…` | Rellena el ID. |
| `BO_HELP=1` | Abre la ayuda. |
| `BO_NO_INSTALL=1` | No se autoinstala al abrirse. |
| `BO_NO_UPDATE=1` | No busca actualizaciones. |
| `BO_FORCE_UPDATE=1 BO_FAKE_VERSION=1.0.0` | Busca actualizaciones aunque sea una compilación de desarrollo, fingiendo ser esa versión. |
| `BO_UPDATE_TARGET=ruta BO_AUTOUPDATE=1` | Instala la actualización en *ruta* y la aplica sin pulsar nada. |
| `BO_UPD_OPEN=1` | Abre la tarjeta de novedades en cuanto hay una actualización. |
| `BO_MANUAL_CHECK=1` | Como pulsar *Buscar actualizaciones* al abrir. |

</details>

<details>
<summary><b>Estructura del proyecto</b></summary>

```
src/
├── main.rs      ventana, fuentes, modos (--demo, --uninstall)
├── app.rs       interfaz: inicio de sesión y panel
├── engine.rs    trabajo en segundo plano: sesión, búsqueda, envío
├── moodle.rs    cliente de la API de Moodle (con la cadena TLS de ULatina incluida)
├── creds.rs     «Recordar mis datos» (DPAPI en Windows)
├── install.rs   autoinstalación, accesos directos y desinstalación
├── update.rs    busca versiones nuevas en GitHub y se actualiza
├── bot.rs       la mascota animada
└── draw.rs      dibujo: iconos, formas, degradados
```

</details>

## ⚠️ Aviso

Proyecto **no oficial**, sin relación con la Universidad Latina de Panamá ni con Moodle.
Las encuestas se envían a tu nombre con la calificación que elijas: úsalo con criterio. Si tu
opinión sobre una materia es distinta, márcala *Por materia* o déjala para responderla tú.

---

## 🌎 English

**Burden Over** is a small native desktop app (Rust + egui) for students at Universidad Latina de
Panamá. Their Moodle locks course modules until the weekly *«Envíanos tu opinión»* feedback survey is
submitted; this app finds every pending one across all your courses and submits them in one click with
the rating you choose (globally or per course), follows surveys that unlock in a chain, and verifies
nothing is left.

- **Download:** [Releases](https://github.com/abrahandejesusaparicio-code/burden-over/releases/latest): `BurdenOver-Windows.exe` or `BurdenOver-Linux.zip`. It installs itself on first run and, from 1.1 on, updates itself in one click.
- **How:** Moodle's mobile web-service API (`moodle_mobile_app`), not browser automation.
- **Privacy:** talks only to the university's Moodle. Optional "remember me" stores your credentials locally (DPAPI-encrypted on Windows, a `0600` file on Linux).
- **Build:** `cargo build --release`; try it offline with `--demo`.

Unofficial and not affiliated with the university or Moodle. Licensed under [MIT](LICENSE).

<div align="center">
<br>
<sub>Hecho para que las encuestas dejen de ser una carga. <i>Burden over.</i></sub>
</div>
