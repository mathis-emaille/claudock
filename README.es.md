<p align="center">
  <img src="docs/assets/header.es.svg" alt="Claudock: todas tus sesiones de Claude Code de un vistazo, con avisos cuando una termina o te necesita" width="100%">
</p>

<h1 align="center">Claudock</h1>

<p align="center">
  <a href="README.md">English</a> ·
  <a href="README.fr.md">Français</a> ·
  <b>Español</b> ·
  <a href="README.de.md">Deutsch</a> ·
  <a href="README.pt-BR.md">Português</a> ·
  <a href="README.zh-CN.md">简体中文</a>
</p>

<p align="center">
  <b>Todas las sesiones de Claude Code de tu equipo, de un vistazo.</b><br>
  Una pequeña app de bandeja para Windows que lista las sesiones de Claude Code abiertas en tus
  terminales, en todas tus cuentas y carpetas de configuración, tanto en Windows como en WSL, y te
  avisa en cuanto una termina o se detiene para preguntarte algo.
</p>

<p align="center">
  <a href="https://github.com/mathis-emaille/claudock/releases/latest">Descargar</a> ·
  <a href="#funciones">Funciones</a> ·
  <a href="#compilar-desde-el-código-fuente">Compilar</a> ·
  <a href="docs/">Documentación</a> ·
  <a href="#apoyar">Apoyar</a>
</p>

<p align="center">
  <a href="https://github.com/mathis-emaille/claudock/releases/latest"><img src="https://img.shields.io/github/v/release/mathis-emaille/claudock?label=release" alt="Latest release"></a>
  <a href="https://github.com/mathis-emaille/claudock/releases"><img src="https://img.shields.io/github/downloads/mathis-emaille/claudock/total" alt="Downloads"></a>
  <img src="https://img.shields.io/badge/platform-Windows%2010%20%7C%2011-0078D6?logo=windows&logoColor=white" alt="Windows 10 and 11">
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-AGPL--3.0-blue" alt="License AGPL-3.0"></a>
  <a href="https://paypal.me/MathisEma"><img src="https://img.shields.io/badge/PayPal-Apoyar%20el%20proyecto-00457C?logo=paypal&logoColor=white" alt="Apoyar en PayPal"></a>
</p>

---

## Funciones

- **Todas tus sesiones en una lista**: en curso, esperándote o terminadas, con el título de la
  sesión, su carpeta, cuánto tiempo lleva en ese estado y un avance de la última respuesta de Claude.
- **Avisos cuando importa**: una notificación nativa cuando una sesión termina (con cuánto tiempo
  trabajó), y una notificación que se queda en pantalla cuando Claude se detiene para hacer una
  pregunta, pedir un permiso o validar un plan. Sonidos breves y suaves, que puedes desactivar.
- **Windows y WSL**: las sesiones se detectan tanto si Claude Code se ejecuta en Windows como en
  cualquier distro de WSL, sin configurar nada.
- **Salta a la terminal**: haz clic en una sesión para traer al frente su pestaña de Windows
  Terminal. Clic derecho para más: copiar el comando de reanudación, abrir la carpeta o VS Code,
  renombrar, fijar, silenciar u ocultar.
- **Widget de barra de tareas**: una barra fina siempre visible para colocar sobre la barra de
  tareas, o una pequeña tarjeta, que se despliega al pasar el ratón para mostrar los detalles.
  Tamaño, posición, colores y contenido son ajustables.
- **Ligera y privada**: unos pocos MB, sin cuenta, sin nube. Solo lee los archivos que Claude Code
  ya escribe en tu disco. Se actualiza sola.

## Instalación

Descarga `Claudock_x.y.z_x64-setup.exe` desde la
[última versión](https://github.com/mathis-emaille/claudock/releases/latest) y ejecútalo.

Requisitos: Windows 10 u 11, y [Claude Code](https://docs.claude.com/en/docs/claude-code) en
Windows o en WSL. La app se actualiza sola. Disponible en inglés, francés, español, alemán, portugués y chino.

## Cómo funciona

Claude Code guarda un pequeño archivo JSON por sesión con su estado (`busy`, `idle`, `waiting`...).
Claudock lee estos archivos en cada carpeta de configuración que encuentra, descarta aquellos cuyo
proceso ha terminado y vigila los cambios de estado para enviar notificaciones. No se envía nada a
Claude, y Claude Code en sí nunca se modifica.

Más en [`docs/architecture.md`](docs/architecture.md).

## Compilar desde el código fuente

```
src/          Interface (HTML, CSS and JavaScript, no build step)
src-tauri/    Desktop app (Tauri 2, Rust)
docs/         Technical documentation
```

Requisitos (Windows): Rust (toolchain MSVC), Node 20+ y las herramientas de compilación C++ de
Visual Studio.

```powershell
npm install
npm run dev       # development
npm run build     # NSIS installer
```

Comprobaciones del código y organización del proyecto: [`docs/building.md`](docs/building.md) y
[`docs/architecture.md`](docs/architecture.md).

## Plataformas

| Sistema | Estado |
|---|---|
| Windows 10 / 11, sesiones en Windows y WSL | Compatible |
| Linux | La lista de sesiones y las notificaciones deberían funcionar, aún sin probar |
| macOS | Aún no compatible |

## Preguntas frecuentes

### ¿Claudock es gratis?

Sí. Claudock es gratuito y de código abierto (AGPL-3.0), sin cuenta y sin suscripción.

### ¿Es una herramienta oficial de Anthropic?

No. Claudock es un proyecto independiente, sin relación con Anthropic. Solo lee los archivos que
Claude Code escribe en tu disco.

### ¿Ve lo que escribo o lo que escribe Claude?

Lee el final de la transcripción local de cada sesión para mostrar su título y un avance de la
última respuesta de Claude, solo en tu equipo. Nada de eso sale de tu PC.

### ¿Qué terminales puede traer al frente?

Windows Terminal, pestaña incluida. Para sesiones en otras terminales o en la terminal integrada de
VS Code, Claudock trae al frente la ventana correspondiente.

### ¿Se recopilan mis datos?

Solo un pequeño ping de uso, que puedes desactivar. Solo me sirve para saber si la app se usa de
verdad. Dos veces al día, Claudock envía la versión de la app, el idioma de la interfaz y un
identificador aleatorio generado en la instalación. Nada sobre tus sesiones, tu código o tu cuenta,
y no se guarda ninguna dirección IP. Para desactivarlo: Ajustes > Sistema > Enviar estadísticas de uso.

## Contribuir

Los issues y pull requests son bienvenidos. Empieza por [`docs/architecture.md`](docs/architecture.md)
para tener un mapa del código.

## Apoyar

Claudock es gratuito y de código abierto. Si te ahorra tiempo, puedes apoyar su desarrollo en
[PayPal](https://paypal.me/MathisEma), o simplemente darle una estrella al repositorio. ¡Gracias!

## Agradecimientos

[Tauri](https://tauri.app) · [Claude Code](https://docs.claude.com/en/docs/claude-code)

## Licencia

Claudock se distribuye bajo la licencia [GNU AGPL-3.0](LICENSE). Puedes usarlo, modificarlo y
compartirlo. Toda versión modificada que distribuyas, o que ofrezcas como servicio en red, debe
publicarse bajo la misma licencia junto con su código fuente.

El nombre y el logotipo de Claudock no están cubiertos por esta licencia. Claude es una marca
registrada de Anthropic.
