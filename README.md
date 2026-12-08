# PhotoRec GUI

Une interface graphique simple et moderne (Tauri + Vue 3) pour **PhotoRec**, l'outil de récupération de données de [CGSecurity](https://www.cgsecurity.org/).

Fini la ligne de commande et les menus ncurses : on choisit un disque, un dossier de destination, un mode d'analyse, et c'est parti.

![PhotoRec GUI - écran principal](docs/screenshots/01-accueil-sombre.png)

---

## 📥 Téléchargement

Rendez-vous dans la section [**Releases**](../../releases/latest) et prenez le fichier qui vous convient :

| Fichier | Description |
| --- | --- |
| `photorec_GUI_x.y.z_x64-setup.exe` | **Recommandé** — installateur Windows (NSIS), installe aussi WebView2 si nécessaire |
| `photorec_GUI_x.y.z_x64_en-US.msi` | Installateur MSI classique (déploiement d'entreprise) |
| `photorec_GUI_x.y.z_x64_portable.zip` | Version portable : à dézipper où vous voulez, aucun passage par un installateur |

> Windows 10/11 64 bits. L'application a besoin des **droits administrateur** : sans eux, impossible de lire les disques au niveau secteur. Un prompt UAC s'affiche donc au lancement.

> ⚠️ Les exécutables ne sont pas signés numériquement : Windows SmartScreen peut afficher un avertissement au premier lancement (« Informations complémentaires » → « Exécuter quand même »).

---

## ✨ Fonctionnalités

- **Détection complète des sources** : partitions avec leur nom, leur modèle de disque et leur espace libre, **disques entiers** (`\\.\PhysicalDriveN`) pour les disques sans lettre, et **images disque** (`.img`, `.dd`, `.iso`, `.raw`).
- **Mode Rapide** : récupération des formats courants (photos, vidéos, documents) en un clic.
- **Mode Expert** : choix fin des types de fichiers et prise en charge des systèmes de fichiers Linux (Ext2/Ext3/Ext4).
- **Suivi en temps réel** : pourcentage, fichiers récupérés, **débit (Mo/s)**, passe en cours, secteur courant, temps restant estimé et temps écoulé.
- **Arrêt propre** de l'analyse à tout moment, avec conservation des fichiers déjà récupérés (le processus PhotoRec est tué par PID, pas par nom d'image).
- **Journal détaillé** de la sortie PhotoRec, consultable et copiable depuis l'application.
- **Garde-fous** : impossible de choisir une destination située sur le disque analysé, alerte si l'espace libre est insuffisant, confirmation avant démarrage.
- **Thème clair / sombre** et **mémoire des réglages** (source, dossier, mode, taille et position de la fenêtre).
- **Détection des mises à jour** : un bandeau apparaît quand une nouvelle version est publiée sur GitHub.

### Mode Expert

| Thème sombre | Thème clair |
| --- | --- |
| ![Mode expert sombre](docs/screenshots/03-expert-sombre.png) | ![Mode expert clair](docs/screenshots/04-expert-clair.png) |

### Analyse et suivi

![Confirmation avant démarrage](docs/screenshots/05-confirmation.png)

| En cours | Interrompue |
| --- | --- |
| ![Analyse en cours](docs/screenshots/06-analyse.png) | ![Analyse interrompue](docs/screenshots/08-interrompu.png) |

### Journal détaillé

![Journal PhotoRec](docs/screenshots/07-journal.png)

---

## 🚀 Comment ça marche

1. **Choisissez le disque source.** Une partition, un disque entier ou une image disque.
2. **Choisissez un dossier de destination.** Il doit être sur un **autre disque** que celui en cours d'analyse (l'application refuse le contraire), et avoir assez d'espace libre.
3. **Lancez la récupération.** PhotoRec lit le disque secteur par secteur et reconstruit les fichiers reconnus dans des sous-dossiers `recup_dir.N`.

Un disque d'1 To complet demande environ 2 à 3 heures. Vous pouvez arrêter l'analyse quand vous voulez : ce qui est déjà récupéré reste sur le disque.

---

## ⚠️ À savoir avant de s'en servir

- **Ne récupérez jamais vers le disque analysé.** Vous écraseriez les données que vous essayez de sauver.
- Si le disque est physiquement défaillant, faites d'abord une **image** du disque, puis analysez l'image (bouton « Analyser une image disque »).
- PhotoRec ne répare pas les noms de fichiers ni l'arborescence : les fichiers récupérés sont nommés automatiquement (`f1234567.jpg`), triés par type.
- L'analyse est **en lecture seule** sur le disque source.

---

## 🛠️ Développement

### Prérequis

- [Node.js](https://nodejs.org/) 18+
- [Rust](https://www.rust-lang.org/tools/install) (toolchain MSVC)
- Visual Studio Build Tools (C++)

### Récupérer les binaires de PhotoRec

Le dossier `src-tauri/binaries/` n'est **pas versionné** (binaires PhotoRec + DLL Cygwin + base terminfo). Un script le reconstruit :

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

### Tests

```bash
cd src-tauri
cargo test
```

### Construire les installateurs et l'archive portable

```bash
npm run tauri build
powershell -ExecutionPolicy Bypass -File scripts/build-portable.ps1
```

Les artefacts arrivent dans `src-tauri/target/release/bundle/`.

### Publication

Le workflow [`.github/workflows/release.yml`](.github/workflows/release.yml) construit tout automatiquement sur GitHub Actions : pousser un tag `v*` crée une release brouillon avec le MSI, l'installateur NSIS et l'archive portable.

---

## 🧱 Stack technique

- **Tauri 2** (Rust) — coquille native, exécution du binaire PhotoRec et parsing de sa sortie console
- **Vue 3** + `<script setup>` + TypeScript
- **Tailwind CSS 4**
- `vt100` / `regex` côté Rust pour extraire la progression depuis l'écran ncurses de PhotoRec
- `Get-Volume` / `Get-Disk` (module Storage) pour la détection des sources et des disques physiques

---

## 📄 Licence et crédits

- Projet distribué sous **GNU General Public License v2** (voir [`LICENSE`](LICENSE)) — cohérent avec la licence de PhotoRec qu'il embarque.
- L'application est fournie telle quelle, sans garantie. La récupération de données reste une opération délicate : **ne travaillez jamais sur l'unique copie de vos données**.
- **PhotoRec** et **TestDisk** sont écrits par Christophe Grenier et distribués sous licence **GNU GPL v2** — voir [cgsecurity.org](https://www.cgsecurity.org/) et `src-tauri/binaries/PHOTOREC-COPYING.txt`.
- Les binaires PhotoRec embarqués proviennent de la distribution officielle Windows x64 de TestDisk/PhotoRec 7.2.
