<div align="center">

<a href="https://burden-over.vercel.app"><img src="docs/banner.jpg" alt="Burden Over: tus encuestas de Moodle, en un solo paso" width="100%"></a>

<br><br>

[![Versión](https://img.shields.io/github/v/release/abrahandejesusaparicio-code/burden-over?style=for-the-badge&color=b4621f&labelColor=2d241e&label=versi%C3%B3n)](https://github.com/abrahandejesusaparicio-code/burden-over/releases/latest)
[![Plataformas](https://img.shields.io/badge/Android%20%7C%20Windows%20%7C%20Linux-6b8f5e?style=for-the-badge&labelColor=2d241e&label=plataformas)](#-instalación)
[![Página](https://img.shields.io/badge/burden--over.vercel.app-c0804f?style=for-the-badge&labelColor=2d241e&label=p%C3%A1gina)](https://burden-over.vercel.app)

### [Descargar para Android](https://github.com/abrahandejesusaparicio-code/burden-over/releases/latest/download/BurdenOver-Android.apk) · [Windows](https://github.com/abrahandejesusaparicio-code/burden-over/releases/latest/download/BurdenOver-Windows.exe) · [Linux](https://github.com/abrahandejesusaparicio-code/burden-over/releases/latest/download/BurdenOver-Linux.zip)

**[Página](https://burden-over.vercel.app)** · **[Instalación](#-instalación)** · **[Uso](#-uso)** · **[Privacidad](#-privacidad)** · **[English](#-english)**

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
| 🔄 **Se actualiza sola** | Cuando hay versión nueva, te muestra las novedades y se descarga y se instala con un toque. |
| 📱 **También en el teléfono** | La misma app, hecha para la pantalla de Android. |
| 📦 **Un solo archivo** | Sin instalar nada más. En la computadora crea sus propios accesos directos. |

<div align="center">
<img src="docs/done.png" alt="Encuestas enviadas y verificadas" width="88%">
</div>

<div align="center">
<img src="docs/telefono.jpg" alt="Burden Over en Android: entrar, elegir la calificación y encuestas enviadas" width="88%">
</div>

## 📥 Instalación

> [!TIP]
> En **[burden-over.vercel.app](https://burden-over.vercel.app)** el botón ya es el de tu equipo. Solo descargas la primera vez: después la app te avisa cuando hay una versión nueva.

### 🤖 Android

1. Descarga **[`BurdenOver-Android.apk`](https://github.com/abrahandejesusaparicio-code/burden-over/releases/latest/download/BurdenOver-Android.apk)** desde el teléfono y ábrelo.
2. Si Android pregunta, permite instalar apps desde tu navegador.
3. Toca **Instalar**.

Funciona en Android 7 o más nuevo. No hay versión para iPhone.

### 🪟 Windows

1. Descarga **[`BurdenOver-Windows.exe`](https://github.com/abrahandejesusaparicio-code/burden-over/releases/latest/download/BurdenOver-Windows.exe)**.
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
  advertencia de Windows, porque no pasa por el navegador). En Android, el teléfono te pide confirmarlo.
- **Más tarde**: la oculta hasta la próxima vez que abras la app.

También puedes buscar cuando quieras: menú de usuario → **Buscar actualizaciones** (ahí mismo
ves qué versión tienes). Si tienes una copia anterior a la 1.1, descarga la nueva a mano una vez y ábrela.

### 🗑️ Desinstalar

Menú de usuario (arriba a la derecha) → **Quitar de este equipo**. Borra la app, sus accesos
directos y tu sesión guardada. También: `burden-over --uninstall`. En Android, como cualquier otra app.

## 🧭 Uso

<img src="docs/login.png" alt="Pantalla de inicio de sesión" width="46%" align="right">

1. **Entra** con tu ID de ULatina y tu contraseña (la misma de Moodle).
   Deja marcado **Recordar mis datos** y no tendrás que volver a escribirlos.
2. La app **busca** tus encuestas pendientes al abrirse.
3. Elige la **calificación** (o ajústala *Por materia*).
4. Pulsa **Enviar N encuestas pendientes**. Cuando termina, comprueba que no se haya desbloqueado ninguna más.

<br clear="right">

## 🔐 Privacidad

- Solo habla con `moodle.ulatina.edu.pa` y, para buscar actualizaciones, con `github.com`. No hay servidores propios, ni analíticas, ni telemetría.
- Guarda sus datos en `~/.config/moodle-opinion-bot/` (Linux), `%APPDATA%\moodle-opinion-bot\` (Windows) o su carpeta privada (Android, fuera de las copias de seguridad):

| Archivo | Contenido |
|---|---|
| `token` | El token de sesión de Moodle. |
| `credentials` | Tu ID y contraseña, **solo si marcas «Recordar mis datos»**. En Windows va cifrado con DPAPI (solo tu cuenta de Windows puede leerlo); en Android, con una clave del almacén seguro del teléfono; en Linux es un archivo legible únicamente por tu usuario (`0600`). |
| `history.json` | Las encuestas enviadas, para la lista de actividad. |

- **Cerrar sesión** borra el token y la contraseña guardada (conserva tu ID para la próxima vez).
- Si cambias tu contraseña de ULatina, la app nota que la guardada ya no sirve, la borra y te la pide.

## ⚠️ Aviso

Proyecto **no oficial**, sin relación con la Universidad Latina de Panamá ni con Moodle.
Las encuestas se envían a tu nombre con la calificación que elijas: úsalo con criterio. Si tu
opinión sobre una materia es distinta, márcala *Por materia* o déjala para responderla tú.

---

## 🌎 English

**Burden Over** is a small app for students at Universidad Latina de Panamá, for Android, Windows and Linux.
Their Moodle locks course modules until the weekly *«Envíanos tu opinión»* feedback survey is submitted; this app
finds every pending one across all your courses and submits them in one tap with the rating you choose (for all
of them or per course), follows surveys that unlock in a chain, and verifies nothing is left.

- **Download:** [burden-over.vercel.app](https://burden-over.vercel.app), or [Android](https://github.com/abrahandejesusaparicio-code/burden-over/releases/latest/download/BurdenOver-Android.apk), [Windows](https://github.com/abrahandejesusaparicio-code/burden-over/releases/latest/download/BurdenOver-Windows.exe) and [Linux](https://github.com/abrahandejesusaparicio-code/burden-over/releases/latest/download/BurdenOver-Linux.zip) directly.
- **Privacy:** it talks only to the university's Moodle, and to GitHub to look for new versions. No servers, no analytics. "Remember me" keeps your details on your own device.

Unofficial and not affiliated with the university or Moodle.

<div align="center">
<br>
<sub>Hecho para que las encuestas dejen de ser una carga. <i>Burden over.</i></sub>
</div>
