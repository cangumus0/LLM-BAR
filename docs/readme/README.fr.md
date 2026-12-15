# LLM-BAR

Une petite application Windows dans la zone de notification qui affiche ce qu'il reste de vos limites d'utilisation pour vos outils de développement IA — Claude, Codex, Gemini (via agy), le quota Claude/GPT dans agy et Grok Build — au même endroit, à côté de l'horloge.

[English](../../README.md) · [English (UK)](README.en-GB.md) · [English (AU)](README.en-AU.md) · [Türkçe](README.tr.md) · [Español (España)](README.es-ES.md) · [Español (Latinoamérica)](README.es-419.md) · [Português (Brasil)](README.pt-BR.md) · [Português (Portugal)](README.pt-PT.md) · [Deutsch](README.de.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Русский](README.ru.md) · [Azərbaycanca](README.az.md) · [العربية](README.ar.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [简体中文](README.zh-Hans.md) · [繁體中文](README.zh-Hant.md)

<p>
  <img src="../card.png" alt="Carte LLM-BAR avec barres d'utilisation, comptes à rebours de réinitialisation et rythme" width="300"/>
  <img src="../settings-language.png" alt="Paramètres, liste des langues" width="300"/>
</p>

## Fonctionnalités

- **Icône dans la zone de notification** affichant le pourcentage restant le plus bas ; vert / jaune / rouge selon vos propres seuils.
- **Carte** (clic gauche ou `Ctrl+Shift+U`) : une tuile par outil avec les fenêtres de 5 heures et hebdomadaire, des barres, les comptes à rebours de réinitialisation et les limites supplémentaires propres à certains modèles (par exemple une limite hebdomadaire Fable distincte sur les forfaits Claude supérieurs).
- **Rythme** : indique de combien de points vous êtes en avance ou en retard par rapport à la consommation attendue pour le temps écoulé dans la fenêtre.
- **Historique d'utilisation** : graphique des pourcentages restants des dernières 24 heures ou 7 jours. Les pourcentages sont conservés uniquement sur votre ordinateur pendant 8 jours.
- **État des services** : un avertissement sur la tuile lorsque Claude, OpenAI ou Cursor signalent un incident sur leur page de statut publique.
- **Paramètres** dans la même fenêtre sans bordure : quelle limite pilote l'icône (5 heures, hebdomadaire ou la plus basse des deux), quelles fenêtres la carte affiche, seuils de couleur avec aperçu, outils, intervalle d'actualisation automatique, démarrage avec Windows, raccourci clavier.
- **18 langues**, suivant par défaut la langue d'affichage de Windows : Türkçe, English (US/UK/Australia), Español (España/Latinoamérica), Português (Brasil/Portugal), Deutsch, Français, Italiano, Русский, Azərbaycanca, العربية, 日本語, 한국어, 简体中文, 繁體中文.
- **Commande `limit`** pour les scripts et les agents : `limit` affiche un tableau, `limit --json` affiche du JSON. `limit --check 20` quitte avec le code 10 lorsqu'une limite est inférieure à 20 % (ajoutez `--tool claude` pour vérifier un seul outil).
- Un seul exécutable natif (Rust, egui). Pas de Python, pas de WebView, pas d'installateur nécessaire.

## Comment les limites sont lues

LLM-BAR interroge **l'outil en ligne de commande propre** à chaque service dans une console masquée (aucune fenêtre n'apparaît jamais). Il **n'appelle aucun modèle, ne dépense aucun token et ne lit pas vos identifiants** — les CLI gèrent elles-mêmes l'authentification.

| Outil | Source |
|---|---|
| Claude | `claude -p /usage` (hooks et serveurs MCP désactivés pour la requête) |
| Codex | `codex app-server` → `account/rateLimits/read` |
| Gemini, Claude/GPT (agy) | `agy -p /usage` (un seul appel, réparti entre les deux groupes de quotas) |
| Grok Build (anciennement Cursor) | `grok usage --json`, avec repli sur `grok agent stdio` → `_x.ai/billing` |

Les outils non installés sont désactivés et verrouillés dans les Paramètres. Les seules requêtes réseau effectuées par l'application elle-même ciblent les pages de statut publiques (`status.claude.com`, `status.openai.com`, `status.cursor.com`), et elles peuvent être désactivées.

## Installation

Téléchargez `LLM-BAR-<version>-windows-x64.zip` depuis [Releases](https://github.com/cangumus0/LLM-BAR/releases), décompressez-le où vous voulez et lancez `ai-limit.exe`. Activez **Démarrer avec Windows** dans les Paramètres si vous le souhaitez. Les exécutables ne sont pas encore signés numériquement, Windows SmartScreen peut donc demander une confirmation au premier lancement.

## Compilation

Nécessite Rust (stable, chaîne d'outils MSVC) sous Windows.

```powershell
cargo build --release
```

Cela produit `target\release\ai-limit.exe` (l'application de la zone de notification) et `target\release\limit.exe` (l'outil console). Lancez `ai-limit.exe` ; activez **Démarrer avec Windows** dans les Paramètres si vous le souhaitez. Les paramètres sont enregistrés dans `%APPDATA%\AI Limitleri\ayar.json`.

```powershell
cargo test
```

## Statut

Projet personnel, Windows uniquement. La prise en charge de Grok Build suit le format de sortie CLI documenté par CodexBar et n'a pas encore été testée avec un compte réel. Les traductions autres que le turc ont été générées automatiquement (Gemini) ; les corrections sont les bienvenues.

## Crédits et remerciements

LLM-BAR s'appuie sur le travail de ces projets :

- **[CodexBar](https://github.com/steipete/CodexBar)** par Peter Steinberger (MIT) — l'application originale pour la barre de menus macOS qui garde visibles les limites de développement IA. Sa documentation des fournisseurs (en particulier la façon dont Grok Build / Cursor et la CLI Grok rapportent l'utilisation) a guidé nos lecteurs.
- **[Win-CodexBar](https://github.com/nesszer/Win-CodexBar)** (MIT) — le portage Windows de CodexBar. Idées reprises : l'indicateur de rythme, le raccourci global, la vérification de l'état des fournisseurs, le suivi de la langue d'affichage de Windows et une fenêtre de paramètres organisée en sections.
- **[simple-icons](https://github.com/simple-icons/simple-icons)** (CC0) — logos Claude et OpenAI.
- **[Lobe Icons](https://github.com/lobehub/lobe-icons)** (MIT) — logos Gemini, Antigravity et Grok.
- Construit avec [egui / eframe](https://github.com/emilk/egui), [tray-icon](https://github.com/tauri-apps/tray-icon), [global-hotkey](https://github.com/tauri-apps/global-hotkey), [resvg](https://github.com/linebender/resvg) et [ureq](https://github.com/algesten/ureq).

Aucun code n'a été copié depuis CodexBar ou Win-CodexBar ; consultez [THIRD_PARTY_NOTICES.md](../../THIRD_PARTY_NOTICES.md) pour les licences des ressources incluses. Les noms de produits et logos sont des marques déposées de leurs propriétaires respectifs et ne sont utilisés que pour identifier chaque service.

## Licence

[MIT](../../LICENSE)
