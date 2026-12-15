# LLM-BAR

Una pequeña aplicación para la bandeja del sistema de Windows que muestra cuánto te queda de los límites de uso de tus herramientas de programación con IA — Claude, Codex, Gemini (mediante agy), la cuota de Claude/GPT en agy y Grok Build — todo en un mismo sitio, junto al reloj.

[English](../../README.md) · [English (UK)](README.en-GB.md) · [English (AU)](README.en-AU.md) · [Türkçe](README.tr.md) · [Español (España)](README.es-ES.md) · [Español (Latinoamérica)](README.es-419.md) · [Português (Brasil)](README.pt-BR.md) · [Português (Portugal)](README.pt-PT.md) · [Deutsch](README.de.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Русский](README.ru.md) · [Azərbaycanca](README.az.md) · [العربية](README.ar.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [简体中文](README.zh-Hans.md) · [繁體中文](README.zh-Hant.md)

<p>
  <img src="../card.png" alt="Tarjeta de LLM-BAR con barras de uso, cuentas atrás de reinicio y ritmo" width="300"/>
  <img src="../settings-language.png" alt="Ajustes, lista de idiomas" width="300"/>
</p>

## Funcionalidades

- **Icono en la bandeja** con el porcentaje restante más bajo; verde / amarillo / rojo según tus propios umbrales.
- **Tarjeta** (clic izquierdo o `Ctrl+Shift+U`): un recuadro por herramienta con las ventanas de 5 horas y semanal, barras, cuentas atrás de reinicio y límites adicionales específicos por modelo (p. ej., un límite semanal independiente de Fable en planes superiores de Claude).
- **Ritmo**: cuántos puntos vas por delante o por detrás del uso esperado según el tiempo transcurrido en la ventana.
- **Historial de uso**: gráfico de los porcentajes restantes de las últimas 24 horas o 7 días. Los porcentajes se guardan solo en tu ordenador durante 8 días.
- **Estado del servicio**: un aviso en el recuadro cuando Claude, OpenAI o Cursor informan de una incidencia en sus páginas públicas de estado.
- **Ajustes** en la misma ventana sin bordes: qué límite controla el icono (5 horas, semanal o el que sea menor), qué ventanas muestra la tarjeta, umbrales de color con vista previa, herramientas, intervalo de actualización automática, iniciar con Windows y atajo de teclado.
- **18 idiomas**, siguiendo el idioma de pantalla de Windows de forma predeterminada: Türkçe, English (US/UK/Australia), Español (España/Latinoamérica), Português (Brasil/Portugal), Deutsch, Français, Italiano, Русский, Azərbaycanca, العربية, 日本語, 한국어, 简体中文, 繁體中文.
- **Comando `limit`** para scripts y agentes: `limit` imprime una tabla y `limit --json` devuelve JSON. `limit --check 20` termina con el código 10 si algún límite está por debajo del 20 % (añade `--tool claude` para comprobar una sola herramienta).
- Un único ejecutable nativo (Rust, egui). Sin Python, sin WebView y sin instalador.

## Cómo se leen los límites

LLM-BAR consulta el uso a la **propia herramienta de línea de comandos** de cada servicio en una consola oculta (nunca aparece ninguna ventana). **No llama a ningún modelo, no consume tokens y no lee tus credenciales**: las propias CLI se encargan de la autenticación.

| Herramienta | Origen |
|---|---|
| Claude | `claude -p /usage` (hooks y servidores MCP desactivados durante la consulta) |
| Codex | `codex app-server` → `account/rateLimits/read` |
| Gemini, Claude/GPT (agy) | `agy -p /usage` (una sola llamada, dividida en los dos grupos de cuota) |
| Grok Build (antes Cursor) | `grok usage --json`, con respaldo en `grok agent stdio` → `_x.ai/billing` |

Las herramientas que no estén instaladas aparecen desactivadas y bloqueadas en Ajustes. Las únicas peticiones de red que hace la aplicación por sí misma van a las páginas públicas de estado (`status.claude.com`, `status.openai.com`, `status.cursor.com`) y se pueden desactivar.

## Instalación

Descarga `LLM-BAR-<version>-windows-x64.zip` desde [Releases](https://github.com/cangumus0/LLM-BAR/releases), descomprímelo donde quieras y ejecuta `ai-limit.exe`. Activa **Iniciar con Windows** en Ajustes si lo deseas. Los ejecutables aún no están firmados digitalmente, por lo que Windows SmartScreen puede pedir confirmación la primera vez que los abras.

## Compilación

Requiere Rust (estable, toolchain MSVC) en Windows.

```powershell
cargo build --release
```

Esto genera `target\release\ai-limit.exe` (la aplicación de bandeja) y `target\release\limit.exe` (la herramienta de consola). Ejecuta `ai-limit.exe`; activa **Iniciar con Windows** en Ajustes si quieres. Los ajustes se guardan en `%APPDATA%\AI Limitleri\ayar.json`.

```powershell
cargo test
```

## Estado

Proyecto personal, solo para Windows. La compatibilidad con Grok Build sigue el formato de salida de CLI documentado por CodexBar y todavía no se ha probado con una cuenta real. Las traducciones distintas del turco se realizaron por traducción automática (Gemini); cualquier corrección es bienvenida.

## Créditos y agradecimientos

LLM-BAR se apoya en los hombros de estos proyectos:

- **[CodexBar](https://github.com/steipete/CodexBar)** de Peter Steinberger (MIT) — la aplicación original de barra de menús para macOS que mantiene visibles los límites de programación con IA. Su documentación de proveedores (en especial cómo Grok Build / Cursor y la CLI de Grok informan del uso) sirvió de guía para nuestros lectores.
- **[Win-CodexBar](https://github.com/nesszer/Win-CodexBar)** (MIT) — la adaptación de CodexBar para Windows. Ideas tomadas de él: el indicador de ritmo, el atajo global, las comprobaciones de estado de proveedores, seguir el idioma de pantalla de Windows y una ventana de ajustes por secciones.
- **[simple-icons](https://github.com/simple-icons/simple-icons)** (CC0) — logotipos de Claude y OpenAI.
- **[Lobe Icons](https://github.com/lobehub/lobe-icons)** (MIT) — logotipos de Gemini, Antigravity y Grok.
- Construido con [egui / eframe](https://github.com/emilk/egui), [tray-icon](https://github.com/tauri-apps/tray-icon), [global-hotkey](https://github.com/tauri-apps/global-hotkey), [resvg](https://github.com/linebender/resvg) y [ureq](https://github.com/algesten/ureq).

No se ha copiado código de CodexBar ni de Win-CodexBar; consulta [THIRD_PARTY_NOTICES.md](../../THIRD_PARTY_NOTICES.md) para ver las licencias de los recursos incluidos. Los nombres de productos y logotipos son marcas comerciales de sus respectivos propietarios y se utilizan únicamente para identificar cada servicio.

## Licencia

[MIT](../../LICENSE)
