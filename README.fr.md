# Clickpart

**Installeur graphique universel pour Linux : double-cliquez sur .flatpakref, .AppImage, .pkg.tar.zst, .deb, .rpm, .vsix, .jar, .exe, .msi, .run, .sh et archives pour les installer.**

[![License: GPL-3.0](https://img.shields.io/badge/License-GPL%203.0-blue.svg)](https://www.gnu.org/licenses/gpl-3.0)
[![Tauri 2](https://img.shields.io/badge/Tauri-2-blue.svg)](https://tauri.app/)
[![Rust](https://img.shields.io/badge/Rust-1.77+-orange.svg)](https://www.rust-lang.org/)

Clickpart est une surcouche graphique légère autour des commandes d'installation natives de Linux. Il s'enregistre comme gestionnaire par défaut pour les types de fichiers de paquet, vous permettant d'installer n'importe quel fichier supporté par simple double-clic — sans terminal.

Construite avec **Tauri 2 / Rust**, l'application est native, rapide et sans démon.

## Fonctionnalités

- **Zéro configuration** : Fonctionne immédiatement sur Arch, EndeavourOS, Manjaro et autres distributions
- **Support multi-format** : Gère 10+ formats de paquets (voir tableau ci-dessous)
- **Transparent** : Affiche la commande exacte qui sera exécutée avant de la lancer
- **Sûr par défaut** : Demande confirmation pour chaque installation
- **Léger** : Application native Tauri/Rust, pas d'Electron, pas de démon
- **Intégration native** : Utilise `polkit` pour l'élévation de privilèges, associations `.desktop`/MIME standard
- **Mise à jour automatique** : Téléchargement et remplacement de l'AppImage en un clic
- **Gestion des applications** : Liste et désinstalle les applications installées par Clickpart (`~/.local`)

## Formats Supportés

| Format | Commande | Root Requis | Depuis |
|--------|----------|-------------|--------|
| `.pkg.tar.zst` / `.pkg.tar.xz` | `pacman -U` | Oui (polkit) | v0.1 |
| `.flatpakref` / `.flatpak` | `flatpak install` | Non (utilisateur) | v0.1 |
| `.AppImage` | Copie dans `~/.local/bin`, crée `.desktop` et icône | Non | v0.1 |
| `.deb` | `pkexec pacman -U` (déclaré incompatible Arch) | Oui | v0.3 |
| `.rpm` | `pkexec pacman -U` (déclaré incompatible Arch) | Oui | v0.3 |
| `.vsix` | `code --install-extension` | Non | v0.4 |
| `.snap` | `snap install --dangerous` (snapd requis ; signature non vérifiée) | Oui (polkit) | À venir |
| `.shell-extension.zip` | `gnome-extensions install` | Non | À venir |
| `.jar` | `java -jar` | Non | v0.5 |
| `.exe` / `.msi` | Via Wine | Non | v0.5 |
| `.run` / `.sh` | Exécution avec avertissement | Variable | v0.4 |
| PKGBUILD (dossier/archive) | `makepkg -si` | Oui | v0.3 |
| `.tar.gz` / `.zip` / `.7z` / etc. | Heuristique (extraction + entrée de menu) | Non | v0.6 |

## Installation

### Depuis l'AppImage (recommandé)

Téléchargez le dernier `.AppImage` depuis la page [Releases](https://github.com/Estemobs/Clickpart/releases), rendez-le exécutable, puis lancez-le :

```bash
chmod +x Clickpart-*.AppImage
./Clickpart-*.AppImage
```

### Arch Linux / EndeavourOS / Manjaro

Clickpart n'est pas encore sur l'AUR. Le `PKGBUILD` de ce dépôt installe la dernière version publiée sous forme de paquet pacman :

```bash
git clone https://github.com/Estemobs/Clickpart
cd Clickpart/packaging/arch
makepkg -si
```

### Depuis les Sources

```bash
git clone https://github.com/Estemobs/Clickpart
cd Clickpart
npm install
npm run dev        # développement
npm run build      # build (sans bundle)
npm run bundle     # build + paquet AppImage
```

### Dépendances

- Rust 1.77+
- Node.js + npm
- Tauri CLI (`cargo install tauri-cli --version 2`)
- GTK4 + WebKitGTK (pour le build AppImage)
- `pkexec` / polkit, `flatpak`, `pacman`, `makepkg` (selon les formats utilisés)

## Utilisation

Double-cliquez simplement sur n'importe quel fichier supporté dans votre gestionnaire de fichiers, ou lancez depuis le terminal :

```bash
clickpart paquet.pkg.tar.zst
clickpart app.flatpakref
clickpart application.AppImage
```

### Configuration

Lancé depuis une AppImage, Clickpart propose dans **Réglages** de s'ajouter au menu et à « Ouvrir avec » pour les types de fichiers pris en charge. Les applications par défaut que vous avez choisies ne changent pas ; pour un type de fichier sans choix explicite, le bureau peut prendre Clickpart.

Les réglages sont stockés dans `~/.config/clickpart/config.json` :

```json
{
  "confirm_before_install": true,
  "open_log_automatically": true,
  "preferred_scope": "user",
  "check_update": true,
  "update_frequency": "weekly",
  "update_source": "https://api.github.com/repos/Estemobs/Clickpart/releases/latest"
}
```

## Sécurité

Clickpart suit les meilleures pratiques de sécurité :

- **Confirmation par défaut** — vous voyez toujours ce qui va s'exécuter
- **Pas d'interpolation shell** — commandes passées comme listes d'arguments, prévenant l'injection
- **Intégration Polkit** — boîte de dialogue d'authentification standard, pas de `sudo` dans la GUI
- **Journal d'audit complet** — chaque installation loguée dans `~/.local/state/clickpart/history.json`
- **Avertissements pour formats risqués** — `.run`, `.sh`, `.exe` affichent des alertes visibles

## Pourquoi Pas Flatpak ?

Clickpart **ne peut pas être distribué en Flatpak** car la sandbox l'empêcherait d'appeler les gestionnaires de paquets système (`pacman`, `snap`, etc.) ou d'écrire dans les répertoires hôtes comme `/usr` ou `~/.local`. C'est une contrainte architecturale fondamentale — Clickpart doit s'exécuter sur l'hôte.

## Contribuer

1. Forkez le dépôt
2. Créez une branche de fonctionnalité
3. Ajoutez un backend dans `src-tauri/src/main.rs` (fonction `install`)
4. Soumettez une PR

Voir [CONTRIBUTING.md](CONTRIBUTING.md) pour les détails.

## Licence

GPL-3.0-or-later — voir [LICENSE](LICENSE) pour les détails.

## Remerciements

Inspiré par [Bauh](https://github.com/vinifmor/bauh), [Gear Lever](https://github.com/mjakeman/gear-lever), [AppImageLauncher](https://github.com/TheAssassin/AppImageLauncher), et la philosophie Unix : *faire une chose et la faire bien*.
