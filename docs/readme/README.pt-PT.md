# LLM-BAR

Uma pequena aplicação para a área de notificação do Windows que mostra quanto resta dos limites de utilização das tuas ferramentas de programação com IA — Claude, Codex, Gemini (via agy), a quota de Claude/GPT no agy e Grok Build — num só lugar, junto ao relógio.

[English](../../README.md) · [English (UK)](README.en-GB.md) · [English (AU)](README.en-AU.md) · [Türkçe](README.tr.md) · [Español (España)](README.es-ES.md) · [Español (Latinoamérica)](README.es-419.md) · [Português (Brasil)](README.pt-BR.md) · [Português (Portugal)](README.pt-PT.md) · [Deutsch](README.de.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Русский](README.ru.md) · [Azərbaycanca](README.az.md) · [العربية](README.ar.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [简体中文](README.zh-Hans.md) · [繁體中文](README.zh-Hant.md)

<p>
  <img src="../card.png" alt="Cartão do LLM-BAR com barras de utilização, contagens decrescentes de reposição e ritmo" width="300"/>
  <img src="../settings-language.png" alt="Definições, lista de idiomas" width="300"/>
</p>

## Funcionalidades

- **Ícone na área de notificação** com a percentagem restante mais baixa; verde / amarelo / vermelho com os teus próprios limiares.
- **Cartão** (clique esquerdo ou `Ctrl+Shift+U`): um mosaico por ferramenta com as janelas de 5 horas e semanal, barras, contagens decrescentes de reposição e limites adicionais específicos por modelo (por exemplo, um limite semanal separado para o Fable em planos Claude superiores).
- **Ritmo**: quantos pontos estás adiantado ou atrasado face à utilização esperada para o tempo decorrido na janela.
- **Histórico de utilização**: gráfico das percentagens restantes das últimas 24 horas ou 7 dias. As percentagens são guardadas apenas no seu computador, durante 8 dias.
- **Estado dos serviços**: um aviso no mosaico quando a Claude, a OpenAI ou a Cursor reportam um incidente nas respetivas páginas públicas de estado.
- **Definições** na mesma janela sem moldura: que limite controla o ícone (5 horas, semanal ou o mais baixo), que janelas o cartão apresenta, limiares de cor com pré-visualização, ferramentas, intervalo de atualização automática, iniciar com o Windows e tecla de atalho.
- **18 idiomas**, seguindo por predefinição o idioma de apresentação do Windows: Türkçe, English (US/UK/Australia), Español (España/Latinoamérica), Português (Brasil/Portugal), Deutsch, Français, Italiano, Русский, Azərbaycanca, العربية, 日本語, 한국어, 简体中文, 繁體中文.
- **Comando `limit`** para scripts e agentes: `limit` imprime uma tabela, `limit --json` imprime JSON. `limit --check 20` termina com o código 10 quando um limite está abaixo de 20% (adicione `--tool claude` para verificar apenas uma ferramenta).
- Um único executável nativo (Rust, egui). Sem Python, sem WebView, sem necessidade de instalador.

## Como são lidos os limites

O LLM-BAR consulta a **própria ferramenta de linha de comandos** de cada serviço numa consola oculta (nunca aparece qualquer janela). **Não invoca nenhum modelo, não consome tokens e não lê as tuas credenciais** — as CLIs tratam elas próprias da autenticação.

| Ferramenta | Origem |
|---|---|
| Claude | `claude -p /usage` (hooks e servidores MCP desativados para a consulta) |
| Codex | `codex app-server` → `account/rateLimits/read` |
| Gemini, Claude/GPT (agy) | `agy -p /usage` (uma única chamada, dividida pelos dois grupos de quota) |
| Grok Build (anteriormente Cursor) | `grok usage --json`, com alternativa `grok agent stdio` → `_x.ai/billing` |

As ferramentas que não estiverem instaladas ficam desativadas e bloqueadas nas Definições. Os únicos pedidos de rede que a própria aplicação faz destinam-se às páginas públicas de estado (`status.claude.com`, `status.openai.com`, `status.cursor.com`) e podem ser desativados.

## Instalação

Transfere `LLM-BAR-<version>-windows-x64.zip` em [Releases](https://github.com/cangumus0/LLM-BAR/releases), descomprime-o onde quiseres e executa `ai-limit.exe`. Ativa **Iniciar com o Windows** nas Definições, se preferires. Os executáveis ainda não têm assinatura de código, pelo que o Windows SmartScreen poderá pedir confirmação na primeira execução.

## Compilação

Requer Rust (stable, toolchain MSVC) no Windows.

```powershell
cargo build --release
```

Isto gera `target\release\ai-limit.exe` (a aplicação da área de notificação) e `target\release\limit.exe` (a ferramenta de consola). Executa `ai-limit.exe`; ativa **Iniciar com o Windows** nas Definições, se preferires. As definições ficam guardadas em `%APPDATA%\AI Limitleri\ayar.json`.

```powershell
cargo test
```

## Estado

Projeto pessoal, apenas para Windows. O suporte ao Grok Build segue o formato de saída da CLI documentado pelo CodexBar e ainda não foi testado numa conta ativa. As traduções além do turco foram traduzidas automaticamente (Gemini); correções são bem-vindas.

## Créditos e agradecimentos

O LLM-BAR apoia-se nestes projetos:

- **[CodexBar](https://github.com/steipete/CodexBar)** de Peter Steinberger (MIT) — a aplicação original para a barra de menus do macOS que mantém visíveis os limites de programação com IA. A sua documentação de fornecedores (em especial a forma como o Grok Build / Cursor e a CLI do Grok reportam a utilização) orientou os nossos leitores.
- **[Win-CodexBar](https://github.com/nesszer/Win-CodexBar)** (MIT) — a adaptação do CodexBar para Windows. Ideias aproveitadas: o indicador de ritmo, o atalho global, as verificações de estado dos fornecedores, o acompanhamento do idioma de apresentação do Windows e uma janela de definições por secções.
- **[simple-icons](https://github.com/simple-icons/simple-icons)** (CC0) — logótipos da Claude e da OpenAI.
- **[Lobe Icons](https://github.com/lobehub/lobe-icons)** (MIT) — logótipos de Gemini, Antigravity e Grok.
- Construído com [egui / eframe](https://github.com/emilk/egui), [tray-icon](https://github.com/tauri-apps/tray-icon), [global-hotkey](https://github.com/tauri-apps/global-hotkey), [resvg](https://github.com/linebender/resvg) e [ureq](https://github.com/algesten/ureq).

Não foi copiado código do CodexBar nem do Win-CodexBar; consulta [THIRD_PARTY_NOTICES.md](../../THIRD_PARTY_NOTICES.md) para as licenças dos recursos incluídos. Os nomes de produtos e logótipos são marcas registadas dos respetivos proprietários e são utilizados apenas para identificar cada serviço.

## Licença

[MIT](../../LICENSE)
