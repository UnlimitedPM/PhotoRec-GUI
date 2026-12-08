# PhotoRec GUI

Une interface graphique simple et moderne (Tauri + Vue 3) pour **PhotoRec**, l'outil de récupération de données de [CGSecurity](https://www.cgsecurity.org/).

Fini la ligne de commande et les menus ncurses : on choisit un disque, un dossier de destination, un mode d'analyse, et c'est parti.

![PhotoRec GUI - écran principal](docs/screenshots/01-home-dark.png)

---

## 📥 Téléchargement

Rendez-vous dans la section [**Releases**](../../releases/latest) et prenez le fichier qui vous convient :

| Fichier | Description |
| --- | --- |
| `photorec_GUI_x.y.z_x64-setup.exe` | **Recommandé** — installateur Windows (NSIS), installe aussi WebView2 si nécessaire |
| `photorec_GUI_x.y.z_x64_en-US.msi` | Installateur MSI classique (déploiement d'entreprise) |

> Windows 10/11 64 bits. L'application a besoin des **droits administrateur** : sans eux, impossible de lire les disques au niveau secteur. Un prompt UAC s'affiche donc au lancement.

---

## ✨ Fonctionnalités

- **Détection automatique des disques** montés, avec leur capacité.
- **Mode Rapide** : récupération des formats courants (photos, vidéos, documents) en un clic.
- **Mode Expert** : choix des types de fichiers à rechercher, et prise en charge des systèmes de fichiers Linux (Ext2/Ext3/Ext4).
- **Suivi en temps réel** : pourcentage, nombre de fichiers récupérés, temps restant estimé.
- **Arrêt propre** de l'analyse à tout moment, avec conservation des fichiers déjà récupérés.
- **Thème clair / sombre**, mémorisé entre deux lancements.
- **Ouverture directe** du dossier de destination une fois l'analyse terminée.

### Suivi de l'analyse

| En cours | Interrompue |
| --- | --- |
| ![Analyse en cours](docs/screenshots/04-scanning.png) | ![Analyse interrompue](docs/screenshots/06-stopped.png) |

### Mode Expert (thème clair)

![Mode expert](docs/screenshots/02-expert-light.png)

![Écran principal en thème clair](docs/screenshots/03-home-light.png)

---

## 🚀 Comment ça marche

1. **Choisissez le disque source.** Le disque, la partition ou la carte mémoire à analyser.
2. **Choisissez un dossier de destination.** Il doit être sur un **autre disque** que celui en cours d'analyse, et avoir assez d'espace libre.
3. **Lancez la récupération.** PhotoRec lit le disque secteur par secteur et reconstruit les fichiers reconnus dans des sous-dossiers `recup_dir.N`.

Un disque d'1 To complet demande environ 2 à 3 heures. Vous pouvez arrêter l'analyse quand vous voulez : ce qui est déjà récupéré reste sur le disque.

---

## ⚠️ À savoir avant de s'en servir

- **Ne récupérez jamais vers le disque analysé.** Vous écraseriez les données que vous essayez de sauver.
- Si le disque est physiquement défaillant, faites d'abord une **image** du disque, puis analysez l'image.
- PhotoRec ne répare pas les noms de fichiers ni l'arborescence : les fichiers récupérés sont nommés automatiquement (`f1234567.jpg`), triés par type.
- L'analyse est **en lecture seule** sur le disque source.

---

## 🛠️ Développement

### Prérequis

- [Node.js](https://nodejs.org/) 18+
- [Rust](https://www.rust-lang.org/tools/install) (toolchain MSVC)
- Visual Studio Build Tools (C++)

### Récupérer les binaires de PhotoRec

Le dossier `src-tauri/binaries/` n'est **pas versionné** (ce sont les binaires de PhotoRec + les DLL Cygwin + la base terminfo). Un script le reconstruit :

```powershell
powershell -ExecutionPolicy Bypass -File scripts/fetch-photorec.ps1
```

Le script télécharge l'archive officielle, puis copie :

- `photorec_win.exe` → `photorec-x86_64-pc-windows-msvc.exe`
- les DLL Cygwin nécessaires (`cygwin1.dll`, `cygncursesw-10.dll`, …)
- le dossier `63/` (terminfo ncurses) — **indispensable**, sans lui PhotoRec refuse de démarrer

### Lancer en développement

```bash
npm install
npm run tauri dev
```

### Construire les installateurs

```bash
npm run tauri build
```

Les artefacts arrivent dans `src-tauri/target/release/bundle/`.

---

## 🧱 Stack technique

- **Tauri 2** (Rust) — coquille native, exécution du binaire PhotoRec et parsing de sa sortie
- **Vue 3** + `<script setup>` + TypeScript
- **Tailwind CSS 4**
- `vt100` / `regex` côté Rust pour extraire la progression depuis la sortie console de PhotoRec

---

## 📄 Licence et crédits

- L'application est fournie telle quelle, sans garantie. La récupération de données reste une opération délicate : **ne travaillez jamais sur l'unique copie de vos données**.
- **PhotoRec** et **TestDisk** sont écrits par Christophe Grenier et distribués sous licence **GNU GPL v2** — voir [cgsecurity.org](https://www.cgsecurity.org/) et `src-tauri/binaries/PHOTOREC-COPYING.txt`.
- Les binaires PhotoRec embarqués proviennent de la distribution officielle Windows x64 de TestDisk/PhotoRec 7.2.

