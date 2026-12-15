# LLM-BAR

Um pequeno app para a bandeja do Windows que mostra quanto resta dos limites de uso das suas ferramentas de programação com IA — Claude, Codex, Gemini (via agy), a cota de Claude/GPT no agy e Grok Build — tudo em um só lugar, ao lado do relógio.

[English](../../README.md) · [English (UK)](README.en-GB.md) · [English (AU)](README.en-AU.md) · [Türkçe](README.tr.md) · [Español (España)](README.es-ES.md) · [Español (Latinoamérica)](README.es-419.md) · [Português (Brasil)](README.pt-BR.md) · [Português (Portugal)](README.pt-PT.md) · [Deutsch](README.de.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Русский](README.ru.md) · [Azərbaycanca](README.az.md) · [العربية](README.ar.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [简体中文](README.zh-Hans.md) · [繁體中文](README.zh-Hant.md)

<p>
  <img src="../card.png" alt="Cartão do LLM-BAR com barras de uso, contagens regressivas de reset e ritmo" width="300"/>
  <img src="../settings-language.png" alt="Configurações, lista de idiomas" width="300"/>
</p>

## Recursos

- **Ícone na bandeja** com a menor porcentagem restante; verde / amarelo / vermelho com os seus próprios limites.
- **Cartão** (clique esquerdo ou `Ctrl+Shift+U`): um bloco por ferramenta com as janelas de 5 horas e semanal, barras, contagens regressivas de reset e limites extras específicos por modelo (ex.: um limite semanal separado de Fable em planos mais altos do Claude).
- **Ritmo**: quantos pontos você está à frente ou atrás do uso esperado para o tempo decorrido na janela.
- **Histórico de uso**: gráfico das porcentagens restantes das últimas 24 horas ou 7 dias. As porcentagens ficam salvas apenas no seu computador, por 8 dias.
- **Status do serviço**: um aviso no bloco quando Claude, OpenAI ou Cursor relatam um incidente em suas páginas públicas de status.
- **Configurações** na mesma janela sem bordas: qual limite define o ícone (5 horas, semanal ou o que for menor), quais janelas o cartão exibe, limites de cor com prévia, ferramentas, intervalo de atualização automática, iniciar com o Windows e atalho de teclado.
- **18 idiomas**, seguindo o idioma de exibição do Windows por padrão: Türkçe, English (US/UK/Australia), Español (España/Latinoamérica), Português (Brasil/Portugal), Deutsch, Français, Italiano, Русский, Azərbaycanca, العربية, 日本語, 한국어, 简体中文, 繁體中文.
- **Comando `limit`** para scripts e agentes: `limit` imprime uma tabela, `limit --json` imprime JSON. `limit --check 20` encerra com código 10 quando algum limite está abaixo de 20% (adicione `--tool claude` para verificar uma ferramenta).
- Um único executável nativo (Rust, egui). Sem Python, sem WebView e sem necessidade de instalador.

## Como os limites são lidos

O LLM-BAR consulta o uso na **própria ferramenta de linha de comando** de cada ferramenta, em um console oculto (nenhuma janela aparece). Ele **não chama nenhum modelo, não gasta tokens e não lê suas credenciais** — as próprias CLIs cuidam da autenticação.

| Ferramenta | Origem |
|---|---|
| Claude | `claude -p /usage` (hooks e servidores MCP desativados durante a consulta) |
| Codex | `codex app-server` → `account/rateLimits/read` |
| Gemini, Claude/GPT (agy) | `agy -p /usage` (uma chamada, dividida nos dois grupos de cota) |
| Grok Build (anteriormente Cursor) | `grok usage --json`, com fallback para `grok agent stdio` → `_x.ai/billing` |

Ferramentas não instaladas ficam desativadas e bloqueadas nas Configurações. As únicas requisições de rede feitas pelo próprio app são para as páginas públicas de status (`status.claude.com`, `status.openai.com`, `status.cursor.com`), e podem ser desativadas.

## Instalação

Baixe `LLM-BAR-<version>-windows-x64.zip` em [Releases](https://github.com/cangumus0/LLM-BAR/releases), extraia em qualquer pasta e execute `ai-limit.exe`. Ative **Iniciar com o Windows** nas Configurações, se quiser. Os executáveis ainda não têm assinatura de código, então o Windows SmartScreen pode pedir confirmação na primeira execução.

## Compilação

Requer Rust (stable, toolchain MSVC) no Windows.

```powershell
cargo build --release
```

Isso gera `target\release\ai-limit.exe` (o app da bandeja) e `target\release\limit.exe` (a ferramenta de console). Execute `ai-limit.exe`; ative **Iniciar com o Windows** nas Configurações, se quiser. As configurações ficam salvas em `%APPDATA%\AI Limitleri\ayar.json`.

```powershell
cargo test
```

## Status

Projeto pessoal, apenas para Windows. O suporte ao Grok Build segue o formato de saída da CLI documentado pelo CodexBar e ainda não foi testado em uma conta real. As traduções além do turco foram feitas por tradução automática (Gemini); correções são bem-vindas.

## Créditos e agradecimentos

O LLM-BAR se apoia nos ombros destes projetos:

- **[CodexBar](https://github.com/steipete/CodexBar)** de Peter Steinberger (MIT) — o app original da barra de menus do macOS que mantém os limites de programação com IA visíveis. Sua documentação de provedores (em especial como Grok Build / Cursor e a CLI do Grok reportam o uso) guiou nossos leitores.
- **[Win-CodexBar](https://github.com/nesszer/Win-CodexBar)** (MIT) — o port do CodexBar para Windows. Ideias trazidas dele: o indicador de ritmo, o atalho global, as verificações de status dos provedores, seguir o idioma de exibição do Windows e uma janela de configurações em seções.
- **[simple-icons](https://github.com/simple-icons/simple-icons)** (CC0) — logotipos do Claude e da OpenAI.
- **[Lobe Icons](https://github.com/lobehub/lobe-icons)** (MIT) — logotipos do Gemini, Antigravity e Grok.
- Construído com [egui / eframe](https://github.com/emilk/egui), [tray-icon](https://github.com/tauri-apps/tray-icon), [global-hotkey](https://github.com/tauri-apps/global-hotkey), [resvg](https://github.com/linebender/resvg) e [ureq](https://github.com/algesten/ureq).

Nenhum código foi copiado do CodexBar ou do Win-CodexBar; veja [THIRD_PARTY_NOTICES.md](../../THIRD_PARTY_NOTICES.md) para as licenças dos recursos incluídos. Nomes de produtos e logotipos são marcas registradas de seus respectivos proprietários e são usados apenas para identificar cada serviço.

## Licença

[MIT](../../LICENSE)
