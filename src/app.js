(() => {
  "use strict";

  const T = window.__TAURI__ || {};
  const invoke = T.core ? T.core.invoke : async () => { throw new Error("API Tauri indisponible"); };
  const listen = T.event ? T.event.listen : async () => {};
  const dialogOpen = T.dialog ? T.dialog.open : null;

  const $ = (id) => document.getElementById(id);
  const APP_VERSION = "0.8.0";
  const state = {
    file: null,
    busy: false,
    apps: [],
    config: { confirm_before_install: true, open_log_automatically: true, preferred_scope: "user" },
    system: null,
  };

  const TR = {
    fr: {
      app_subtitle: "Installateur graphique universel pour Linux",
      nav_install: "Installer",
      nav_apps: "Applications",
      nav_history: "Historique",
      nav_settings: "Réglages",
      drop_title: "Déposez un fichier ici",
      drop_sub: "ou cliquez pour parcourir vos fichiers",
      clear: "✕ Retirer",
      scope_label: "Portée de l'installation",
      scope_user: "Utilisateur (~/.local) — sans mot de passe",
      scope_system: "Système (tous les utilisateurs) — authentification requise",
      install_btn: "🚀 Installer",
      install_unsupported: "⛔ Format non pris en charge",
      status_ready: "Prêt",
      log_empty: "Le journal d'installation apparaîtra ici…",
      clear_log: "Effacer le journal",
      apps_title: "Applications installées par Clickpart",
      refresh_apps: "Actualiser",
      apps_empty: "Aucune application détectée dans ~/.local.",
      history_title: "Historique des installations",
      clear_history: "Vider",
      history_empty: "Aucune installation pour le moment.",
      confirm_label: "Demander confirmation",
      confirm_desc: "Afficher un récapitulatif avant chaque installation.",
      log_auto_label: "Afficher le journal automatiquement",
      log_auto_desc: "Ouvre la console de sortie dès le début de l'installation.",
      pref_scope_label: "Portée préférée",
      pref_scope_user: "Utilisateur (~/.local)",
      pref_scope_system: "Système",
      update_title: "Mise à jour",
      update_check_label: "Vérifier les mises à jour",
      update_check_desc: "Cherche une nouvelle version sur la source configurée.",
      update_source_label: "Source de mise à jour (API releases)",
      update_freq_label: "Fréquence de vérification",
      update_never: "Jamais",
      update_daily: "Quotidiennement",
      update_weekly: "Chaque semaine",
      update_monthly: "Chaque mois",
      save_settings: "💾 Enregistrer",
      tools_title: "Outils détectés",
      confirm_modal_title: "Confirmer l'installation",
      confirm_modal_ok: "Installer",
      confirm_modal_cancel: "Annuler",
      confirm_root: "Une authentification administrateur sera demandée.",
      confirm_user: "L'installation se fera dans votre dossier utilisateur.",
      uninstall_modal_title: "Désinstaller",
      uninstall_modal_text: "Les fichiers créés par Clickpart vont être supprimés. Aucun autre logiciel ne sera touché.",
      uninstall_modal_ok: "Désinstaller",
      status_installing: "Installation en cours…",
      status_success: "Installation réussie",
      status_failure: "Échec de l'installation",
      toast_success: "Installation réussie ✔",
      toast_settings: "Réglages enregistrés.",
      toast_history_cleared: "Historique vidé.",
      toast_filepicker_unavailable: "Sélecteur de fichiers indisponible.",
      toast_filepicker_error: "Erreur du sélecteur : ",
      toast_update_success: "Mise à jour installée, redémarrage…",
      toast_update_fail: "Echec de la mise à jour : ",
      update_modal_title: "Nouvelle version disponible",
      update_modal_skip: "Ignorer",
      update_modal_install: "Installer la v{version} et redémarrer",
      update_no_changelog: "Aucun descriptif de version.",
      update_current_version: "Version {tag} (actuelle : {current})",
      kernel: "noyau",
      self_install: "🖥️ Ajouter Clickpart au menu et à « Ouvrir avec »",
      pkexec_note: "Les opérations système utilisent",
      loading: "Chargement…",
      system_unknown: "Système inconnu",
      apps_error: "Impossible de lister les applications.",
      picker_title: "Choisir un fichier à installer",
      picker_packages: "Paquets et applications",
      picker_all: "Tous les fichiers",
      // Messages of the Rust side (msg! in main.rs)
      raw: "{text}",
      label_pkgbuild_dir: "Dossier PKGBUILD",
      label_pkgbuild: "Fichier PKGBUILD",
      desc_pkgbuild: "Compile le paquet avec makepkg puis l'installe avec pacman.",
      label_dir: "Dossier",
      desc_dir: "Ce dossier ne contient pas de PKGBUILD.",
      label_pacman: "Paquet Arch (pacman)",
      desc_pacman: "Installe le paquet avec pacman -U (authentification administrateur requise).",
      label_appimage: "AppImage",
      desc_appimage: "Copie l'AppImage dans ~/.local/bin et crée une entrée de menu.",
      label_flatpakref: "Référence Flatpak",
      desc_flatpakref: "Installe l'application depuis sa référence Flatpak.",
      label_flatpak: "Bundle Flatpak",
      desc_flatpak: "Installe le bundle Flatpak local.",
      label_gnome_extension: "Extension GNOME Shell",
      desc_gnome_extension: "Installe l'extension avec gnome-extensions install.",
      label_archive: "Archive",
      desc_archive: "Extrait l'archive dans ~/.local/opt et crée une entrée de menu si possible.",
      label_jar: "Application Java",
      desc_jar: "Lance l'application avec java -jar.",
      label_vsix: "Extension VS Code",
      desc_vsix: "Installe l'extension avec code --install-extension.",
      label_run: "Script d'installation .run",
      desc_run: "Script interactif : Clickpart ne peut pas le piloter sans terminal.",
      label_windows: "Application Windows",
      desc_windows: "Lance l'installeur avec Wine.",
      label_deb: "Paquet Debian",
      desc_deb: "Format Debian : non installable directement sur Arch Linux.",
      label_rpm: "Paquet RPM",
      desc_rpm: "Format RPM : non installable directement sur Arch Linux.",
      label_snap: "Paquet Snap",
      desc_snap: "Installe le paquet local avec snap install --dangerous : sa signature n'est pas vérifiée.",
      desc_snap_missing: "Format Snap : snapd est requis et n'est pas installé.",
      label_unknown: "Format inconnu",
      desc_unknown: "Clickpart ne reconnaît pas ce type de fichier.",
      note_arch_only: "Uniquement pour les distributions basées sur Arch",
      note_debian_only: "Uniquement pour les distributions basées sur Debian",
      note_fedora_only: "Uniquement pour les distributions basées sur Fedora ou Red Hat",
      note_manual: "Installation manuelle requise",
      note_snapd_missing: "snapd n'est pas installé",
      phase_auth: "Authentification administrateur (polkit)…",
      phase_copy_appimage: "Copie de l'AppImage dans ~/.local/bin…",
      phase_menu_entry: "Création de l'entrée de menu…",
      phase_flatpak: "Installation Flatpak…",
      phase_extract: "Extraction de l'archive…",
      phase_makepkg: "Compilation avec makepkg…",
      phase_install_built: "Installation du paquet compilé…",
      phase_java: "Lancement de l'application Java…",
      phase_vsix: "Installation de l'extension VS Code…",
      phase_gnome_extension: "Installation de l'extension GNOME Shell…",
      phase_wine: "Lancement avec Wine…",
      done_package: "Paquet installé avec succès.",
      done_snap: "Snap installé avec succès.",
      done_appimage: "AppImage installée dans {path}. Entrée de menu : {entry}",
      done_appimage_details: "Lancez-la depuis le menu ou avec : {command}",
      done_flatpak: "Application Flatpak installée.",
      done_archive: "Archive extraite dans {path}.",
      menu_entry: "Entrée de menu : {path}",
      no_executable: "Aucun exécutable trouvé : lancez le programme manuellement.",
      done_built: "Paquet compilé : {path}",
      done_built_details: "Compilation réussie, mais pkexec est absent. Installez manuellement :\nsudo pacman -U {path}",
      done_built_installed: "Paquet compilé et installé.",
      done_java: "Application Java lancée.",
      done_vsix: "Extension installée.",
      done_gnome_extension: "Extension installée. Reconnectez-vous à votre session, puis activez-la dans l'application Extensions.",
      done_wine: "Installeur Windows lancé avec Wine.",
      uninstalled: "{name} désinstallé.",
      uninstalled_partly: "Désinstallation de {name} incomplète.",
      removed_nothing: "Aucun fichier supprimé.",
      removed_files: "Supprimé :\n{files}",
      removed_failures: "Échecs :\n{files}",
      err_file_not_found: "Fichier introuvable : {error}",
      err_file_name: "Nom de fichier invalide",
      err_spawn: "Impossible de lancer « {program} » : {error}",
      err_wait: "Erreur pendant l'attente de « {program} » : {error}",
      err_task: "Tâche interrompue : {error}",
      err_exit_code: "{program} a échoué (code {code}).",
      err_not_found: "{program} est introuvable.",
      err_not_found_package: "{program} est introuvable (paquet {package}).",
      err_no_pkexec: "pkexec est introuvable. Installez polkit ou lancez : {command} <fichier>",
      err_no_snap: "snap est introuvable : installez et activez snapd.",
      err_no_gnome_extensions: "gnome-extensions est introuvable : GNOME Shell est requis.",
      err_not_authorized: "Installation annulée ou authentification refusée.",
      err_create_bin: "Impossible de créer ~/.local/bin : {error}",
      err_copy: "Copie impossible : {error}",
      err_extract: "Extraction échouée (code {code}).\n{output}",
      err_no_package_built: "Aucun paquet produit par makepkg.",
      err_run_script: "Les scripts .run sont interactifs : lancez-le dans un terminal avec « sh fichier.run ».",
      err_unsupported: "Format non pris en charge.",
      err_menu_entry_path: "Chemin d'entrée de menu invalide.",
      err_menu_entry_missing: "Entrée de menu introuvable.",
      err_no_program: "Impossible de déterminer le programme à désinstaller.",
      err_program_missing: "Le programme associé est introuvable (déjà désinstallé ?).",
      err_open_url: "Impossible d'ouvrir l'URL : {error}",
      err_exe_dir: "Dossier de l'exécutable introuvable",
      err_release_api: "Impossible de contacter l'API de release : {error}",
      err_release_no_asset: "Aucun binaire de mise à jour trouvé dans la release",
      err_release_no_appimage: "Aucune AppImage trouvée dans la release",
      err_release_no_url: "URL de téléchargement manquante",
      err_no_checksum: "Release sans empreinte SHA-256 : mise à jour refusée par sécurité",
      err_checksum_download: "Impossible de récupérer l'empreinte SHA-256 : {error}",
      err_checksum_unreadable: "Fichier d'empreinte SHA-256 illisible : mise à jour refusée",
      err_checksum_mismatch: "Empreinte SHA-256 invalide (attendue {expected}, obtenue {actual}) : mise à jour annulée",
      err_download: "Échec du téléchargement : {error}",
      err_replace_exe: "Impossible de remplacer l'exécutable : {error}",
    },
    en: {
      app_subtitle: "Universal graphical installer for Linux",
      nav_install: "Install",
      nav_apps: "Apps",
      nav_history: "History",
      nav_settings: "Settings",
      drop_title: "Drop a file here",
      drop_sub: "or click to browse your files",
      clear: "✕ Clear",
      scope_label: "Installation scope",
      scope_user: "User (~/.local) — no password",
      scope_system: "System (all users) — authentication required",
      install_btn: "🚀 Install",
      install_unsupported: "⛔ Format not supported",
      status_ready: "Ready",
      log_empty: "The installation log will appear here…",
      clear_log: "Clear log",
      apps_title: "Applications installed by Clickpart",
      refresh_apps: "Refresh",
      apps_empty: "No applications detected in ~/.local.",
      history_title: "Installation history",
      clear_history: "Clear",
      history_empty: "No installations yet.",
      confirm_label: "Require confirmation",
      confirm_desc: "Show a summary before each installation.",
      log_auto_label: "Show log automatically",
      log_auto_desc: "Opens the output console at the start of installation.",
      pref_scope_label: "Preferred scope",
      pref_scope_user: "User (~/.local)",
      pref_scope_system: "System",
      update_title: "Update",
      update_check_label: "Check for updates",
      update_check_desc: "Looks for a new version on the configured source.",
      update_source_label: "Update source (releases API)",
      update_freq_label: "Check frequency",
      update_never: "Never",
      update_daily: "Daily",
      update_weekly: "Weekly",
      update_monthly: "Monthly",
      save_settings: "💾 Save",
      tools_title: "Tools detected",
      confirm_modal_title: "Confirm installation",
      confirm_modal_ok: "Install",
      confirm_modal_cancel: "Cancel",
      confirm_root: "Administrator authentication will be required.",
      confirm_user: "Installation will be done in your user folder.",
      uninstall_modal_title: "Uninstall",
      uninstall_modal_text: "Files created by Clickpart will be deleted. No other software will be touched.",
      uninstall_modal_ok: "Uninstall",
      status_installing: "Installation in progress…",
      status_success: "Installation successful",
      status_failure: "Installation failed",
      toast_success: "Installation successful ✔",
      toast_settings: "Settings saved.",
      toast_history_cleared: "History cleared.",
      toast_filepicker_unavailable: "File picker unavailable.",
      toast_filepicker_error: "File picker error: ",
      toast_update_success: "Update installed, restarting…",
      toast_update_fail: "Update failed: ",
      update_modal_title: "New version available",
      update_modal_skip: "Skip",
      update_modal_install: "Install v{version} and restart",
      update_no_changelog: "No release notes.",
      update_current_version: "Version {tag} (current: {current})",
      kernel: "kernel",
      self_install: "🖥️ Add Clickpart to the menu and to “Open with”",
      pkexec_note: "System operations use",
      loading: "Loading…",
      system_unknown: "Unknown system",
      apps_error: "Cannot list the applications.",
      picker_title: "Choose a file to install",
      picker_packages: "Packages and applications",
      picker_all: "All files",
      // Messages of the Rust side (msg! in main.rs)
      raw: "{text}",
      label_pkgbuild_dir: "PKGBUILD folder",
      label_pkgbuild: "PKGBUILD file",
      desc_pkgbuild: "Builds the package with makepkg, then installs it with pacman.",
      label_dir: "Folder",
      desc_dir: "This folder does not contain a PKGBUILD.",
      label_pacman: "Arch package (pacman)",
      desc_pacman: "Installs the package with pacman -U (administrator authentication required).",
      label_appimage: "AppImage",
      desc_appimage: "Copies the AppImage to ~/.local/bin and creates a menu entry.",
      label_flatpakref: "Flatpak reference",
      desc_flatpakref: "Installs the application from its Flatpak reference.",
      label_flatpak: "Flatpak bundle",
      desc_flatpak: "Installs the local Flatpak bundle.",
      label_gnome_extension: "GNOME Shell extension",
      desc_gnome_extension: "Installs the extension with gnome-extensions install.",
      label_archive: "Archive",
      desc_archive: "Extracts the archive to ~/.local/opt and creates a menu entry if possible.",
      label_jar: "Java application",
      desc_jar: "Starts the application with java -jar.",
      label_vsix: "VS Code extension",
      desc_vsix: "Installs the extension with code --install-extension.",
      label_run: ".run installation script",
      desc_run: "Interactive script: Clickpart cannot drive it without a terminal.",
      label_windows: "Windows application",
      desc_windows: "Starts the installer with Wine.",
      label_deb: "Debian package",
      desc_deb: "Debian format: cannot be installed directly on Arch Linux.",
      label_rpm: "RPM package",
      desc_rpm: "RPM format: cannot be installed directly on Arch Linux.",
      label_snap: "Snap package",
      desc_snap: "Installs the local package with snap install --dangerous: its signature is not checked.",
      desc_snap_missing: "Snap format: snapd is required and is not installed.",
      label_unknown: "Unknown format",
      desc_unknown: "Clickpart does not recognize this type of file.",
      note_arch_only: "Only for Arch-based distributions",
      note_debian_only: "Only for Debian-based distributions",
      note_fedora_only: "Only for Fedora or Red Hat-based distributions",
      note_manual: "Manual installation required",
      note_snapd_missing: "snapd is not installed",
      phase_auth: "Administrator authentication (polkit)…",
      phase_copy_appimage: "Copying the AppImage to ~/.local/bin…",
      phase_menu_entry: "Creating the menu entry…",
      phase_flatpak: "Flatpak installation…",
      phase_extract: "Extracting the archive…",
      phase_makepkg: "Building with makepkg…",
      phase_install_built: "Installing the built package…",
      phase_java: "Starting the Java application…",
      phase_vsix: "Installing the VS Code extension…",
      phase_gnome_extension: "Installing the GNOME Shell extension…",
      phase_wine: "Starting with Wine…",
      done_package: "Package installed.",
      done_snap: "Snap installed.",
      done_appimage: "AppImage installed in {path}. Menu entry: {entry}",
      done_appimage_details: "Start it from the menu or with: {command}",
      done_flatpak: "Flatpak application installed.",
      done_archive: "Archive extracted to {path}.",
      menu_entry: "Menu entry: {path}",
      no_executable: "No executable found: start the program manually.",
      done_built: "Package built: {path}",
      done_built_details: "The build succeeded, but pkexec is missing. Install manually:\nsudo pacman -U {path}",
      done_built_installed: "Package built and installed.",
      done_java: "Java application started.",
      done_vsix: "Extension installed.",
      done_gnome_extension: "Extension installed. Log out and back in, then turn it on in the Extensions app.",
      done_wine: "Windows installer started with Wine.",
      uninstalled: "{name} uninstalled.",
      uninstalled_partly: "{name} was only partly uninstalled.",
      removed_nothing: "No file deleted.",
      removed_files: "Deleted:\n{files}",
      removed_failures: "Failures:\n{files}",
      err_file_not_found: "File not found: {error}",
      err_file_name: "Invalid file name",
      err_spawn: "Cannot start “{program}”: {error}",
      err_wait: "Error while waiting for “{program}”: {error}",
      err_task: "Task interrupted: {error}",
      err_exit_code: "{program} failed (code {code}).",
      err_not_found: "{program} was not found.",
      err_not_found_package: "{program} was not found (package {package}).",
      err_no_pkexec: "pkexec was not found. Install polkit or run: {command} <file>",
      err_no_snap: "snap was not found: install and enable snapd.",
      err_no_gnome_extensions: "gnome-extensions was not found: GNOME Shell is required.",
      err_not_authorized: "Installation cancelled or authentication refused.",
      err_create_bin: "Cannot create ~/.local/bin: {error}",
      err_copy: "Cannot copy the file: {error}",
      err_extract: "Extraction failed (code {code}).\n{output}",
      err_no_package_built: "makepkg produced no package.",
      err_run_script: ".run scripts are interactive: run it in a terminal with “sh file.run”.",
      err_unsupported: "Format not supported.",
      err_menu_entry_path: "Invalid menu entry path.",
      err_menu_entry_missing: "Menu entry not found.",
      err_no_program: "Cannot tell which program to uninstall.",
      err_program_missing: "The program was not found (already uninstalled?).",
      err_open_url: "Cannot open the URL: {error}",
      err_exe_dir: "The folder of the executable was not found",
      err_release_api: "Cannot reach the release API: {error}",
      err_release_no_asset: "The release contains no update file",
      err_release_no_appimage: "The release contains no AppImage",
      err_release_no_url: "Missing download URL",
      err_no_checksum: "Release without a SHA-256 checksum: update refused for safety",
      err_checksum_download: "Cannot download the SHA-256 checksum: {error}",
      err_checksum_unreadable: "Unreadable SHA-256 checksum file: update refused",
      err_checksum_mismatch: "Invalid SHA-256 checksum (expected {expected}, got {actual}): update cancelled",
      err_download: "Download failed: {error}",
      err_replace_exe: "Cannot replace the executable: {error}",
    },
  };

  const LANG = (navigator.language || "fr").startsWith("fr") ? "fr" : "en";

  function t(key, params = {}) {
    return TR[LANG][key].replace(/\{(\w+)\}/g, (_, name) => params[name]);
  }

  // A message or an error of the Rust side: { key, params }, or plain text.
  function tr(m) {
    if (!m || typeof m.key !== "string") return String(m);
    return m.key in TR[LANG] ? t(m.key, m.params) : m.key;
  }

  document.documentElement.lang = LANG;
  document.querySelectorAll("[data-i18n]").forEach((el) => { el.textContent = t(el.dataset.i18n); });

  const icons = {
    pacman: "🗃️", appimage: "🚀", flatpakref: "🫧", flatpak: "🫧",
    archive: "🗜️", pkgbuild: "🔨", jar: "☕", vsix: "🧩", "gnome-extension": "🧩",
    windows: "🍷", run: "⚙️", deb: "📦", rpm: "📦", snap: "📦", unknown: "❓",
  };

  function fmtSize(bytes) {
    if (!bytes) return "—";
    const u = LANG === "fr" ? ["o", "Ko", "Mo", "Go"] : ["B", "KB", "MB", "GB"];
    let i = 0, n = bytes;
    while (n >= 1024 && i < u.length - 1) { n /= 1024; i++; }
    return `${n.toFixed(i === 0 ? 0 : 1)} ${u[i]}`;
  }

  function toast(msg, kind = "") {
    const el = $("toast");
    el.textContent = msg;
    el.className = "toast show " + kind;
    clearTimeout(el._t);
    el._t = setTimeout(() => { el.className = "toast " + kind; }, 4200);
  }

  function setStatus(text, kind = "") {
    $("statusBar").style.display = "flex";
    $("statusText").textContent = text;
    $("statusDot").className = "dot " + kind;
  }

  function logLine(text, stream = "stdout") {
    const log = $("log");
    log.style.display = "block";
    const empty = log.querySelector(".empty");
    if (empty) empty.remove();
    const span = document.createElement("span");
    span.className = "l-" + stream;
    span.textContent = text + "\n";
    log.appendChild(span);
    log.scrollTop = log.scrollHeight;
  }

  function clearLog() {
    $("log").innerHTML = '<span class="empty">' + t("log_empty") + "</span>";
    $("statusBar").style.display = "none";
  }

  // ------------------------------- Navigation
  document.querySelectorAll("nav button").forEach((btn) => {
    btn.addEventListener("click", () => {
      document.querySelectorAll("nav button").forEach((b) => b.classList.remove("active"));
      document.querySelectorAll(".view").forEach((v) => v.classList.remove("active"));
      btn.classList.add("active");
      $("view-" + btn.dataset.view).classList.add("active");
      if (btn.dataset.view === "history") renderHistory();
      if (btn.dataset.view === "apps") loadApps();
    });
  });

  // ------------------------------- Selection de fichier
  async function pickFile() {
    if (!dialogOpen) { toast(t("toast_filepicker_unavailable"), "err"); return; }
    try {
      const selected = await dialogOpen({
        multiple: false,
        directory: false,
        title: t("picker_title"),
        filters: [
          { name: t("picker_packages"), extensions: ["pkg.tar.zst", "pkg.tar.xz", "pkg.tar.gz", "AppImage", "flatpakref", "flatpak", "deb", "rpm", "snap", "jar", "vsix", "shell-extension.zip", "run", "exe", "msi"] },
          { name: "Archives", extensions: ["zip", "7z", "tar", "gz", "xz", "zst", "bz2", "tgz"] },
          { name: t("picker_all"), extensions: ["*"] },
        ],
      });
      if (selected) loadFile(typeof selected === "string" ? selected : selected.path);
    } catch (e) {
      toast(t("toast_filepicker_error") + tr(e), "err");
    }
  }

  async function loadFile(path) {
    if (!path) return;
    try {
      const info = await invoke("detect_format", { path });
      state.file = info;
      renderFile(info);
      $("clearBtn").disabled = false;
      clearLog();
    } catch (e) {
      toast(tr(e), "err");
    }
  }

  function renderFile(info) {
    $("fileCard").style.display = "block";
    $("fileIco").textContent = icons[info.format] || "📄";
    $("fileName").textContent = info.name;
    $("fileMeta").textContent = `${fmtSize(info.size)} · ${info.path}`;
    const badge = $("fileBadge");
    badge.textContent = tr(info.label);
    badge.className = "badge" + (info.supported ? "" : " err");
    $("fileDesc").textContent = tr(info.description);

    const scopeField = $("scopeField");
    const relevant = ["pacman", "flatpakref", "flatpak", "pkgbuild"].includes(info.format);
    scopeField.style.display = relevant ? "block" : "none";
    $("scope").value = state.config.preferred_scope || "user";

    const btn = $("installBtn");
    btn.disabled = !info.supported || state.busy;
    btn.textContent = info.supported ? t("install_btn") : t("install_unsupported");
  }

  function resetFile() {
    state.file = null;
    $("fileCard").style.display = "none";
    $("clearBtn").disabled = true;
    clearLog();
  }

  // ------------------------------- Installation
  function askConfirm(info) {
    return new Promise((resolve) => {
      const modal = $("modal");
      $("modalTitle").textContent = t("confirm_modal_title");
      $("modalOk").textContent = t("confirm_modal_ok");
      $("modalText").textContent = `${tr(info.label)} — ${info.name}. ${info.needs_root ? t("confirm_root") : t("confirm_user")}`;
      $("modalCmd").textContent = info.path;
      modal.classList.add("show");

      const done = (v) => {
        modal.classList.remove("show");
        $("modalOk").onclick = null;
        $("modalCancel").onclick = null;
        resolve(v);
      };
      $("modalOk").onclick = () => done(true);
      $("modalCancel").onclick = () => done(false);
    });
  }

  function askUninstall(app) {
    return new Promise((resolve) => {
      const modal = $("modal");
      $("modalTitle").textContent = t("uninstall_modal_title") + " " + app.name;
      $("modalOk").textContent = t("uninstall_modal_ok");
      $("modalText").textContent = t("uninstall_modal_text");
      $("modalCmd").textContent = app.location;
      modal.classList.add("show");

      const done = (v) => {
        modal.classList.remove("show");
        $("modalOk").onclick = null;
        $("modalCancel").onclick = null;
        resolve(v);
      };
      $("modalOk").onclick = () => done(true);
      $("modalCancel").onclick = () => done(false);
    });
  }

  async function doInstall() {
    const info = state.file;
    if (!info || state.busy) return;

    if (state.config.confirm_before_install) {
      const ok = await askConfirm(info);
      if (!ok) return;
    }

    state.busy = true;
    $("installBtn").disabled = true;
    clearLog();
    if (state.config.open_log_automatically) $("log").style.display = "block";
    setStatus(t("status_installing"), "run");
    $("installProgress").removeAttribute("value"); // indeterminate until a percentage shows up
    $("installProgress").style.display = "";

    try {
      const res = await invoke("install", {
        path: info.path,
        format: info.format,
        scope: $("scope").value,
      });
      if (res.success) {
        setStatus(t("status_success"), "ok");
        toast(t("toast_success"), "ok");
        logLine("\n✔ " + tr(res.message), "phase");
      } else {
        setStatus(t("status_failure"), "err");
        toast(tr(res.message), "err");
        logLine("\n✖ " + tr(res.message), "phase");
      }
      res.details.map(tr).filter(Boolean).forEach((line) => logLine(line));
    } catch (e) {
      setStatus(t("status_failure"), "err");
      toast(tr(e), "err");
      logLine("\n✖ " + tr(e), "phase");
    } finally {
      $("installProgress").style.display = "none";
      state.busy = false;
      $("installBtn").disabled = false;
      loadHistory();
      loadApps();
    }
  }

  // ------------------------------- Historique
  async function loadHistory() {
    try {
      const entries = await invoke("get_history");
      state.history = entries;
      if ($("view-history").classList.contains("active")) renderHistory();
    } catch (_) {}
  }

  function renderHistory() {
    const list = $("historyList");
    const entries = state.history || [];
    if (!entries.length) {
      list.innerHTML = '<div class="empty-state">' + t("history_empty") + "</div>";
      return;
    }
    list.innerHTML = "";
    entries.forEach((e) => {
      const row = document.createElement("div");
      row.className = "history-item";
      const ok = e.status === "success";
      row.innerHTML = `
        <div class="h-ico">${ok ? "✅" : "❌"}</div>
        <div style="min-width:0">
          <div class="h-file"></div>
          <div class="h-meta"></div>
          <div class="h-msg"></div>
        </div>`;
      row.querySelector(".h-file").textContent = e.file.split("/").pop();
      row.querySelector(".h-meta").textContent = `${e.timestamp} · ${e.format}`;
      row.querySelector(".h-msg").textContent = e.msg ? tr(e.msg) : e.message;
      list.appendChild(row);
    });
  }

  // ------------------------------- Applications installées
  async function loadApps() {
    const list = $("appsList");
    try {
      state.apps = await invoke("list_installed");
      renderApps();
    } catch (e) {
      list.innerHTML = '<div class="empty-state">' + t("apps_error") + "</div>";
    }
  }

  function renderApps() {
    const list = $("appsList");
    const apps = state.apps || [];
    if (!apps.length) {
      list.innerHTML = '<div class="empty-state">' + t("apps_empty") + "</div>";
      return;
    }
    list.innerHTML = "";
    apps.forEach((app) => {
      const row = document.createElement("div");
      row.className = "history-item";
      row.innerHTML = `
        <div class="h-ico">📦</div>
        <div style="min-width:0;flex:1">
          <div class="h-file"></div>
          <div class="h-meta"></div>
        </div>
        <button class="btn danger" style="padding:6px 12px;font-size:12px;align-self:center">${t("uninstall_modal_ok")}</button>`;
      row.querySelector(".h-file").textContent = app.name;
      row.querySelector(".h-meta").textContent = app.location;
      row.querySelector("button").addEventListener("click", () => uninstall(app));
      list.appendChild(row);
    });
  }

  async function uninstall(app) {
    if (!(await askUninstall(app))) return;
    try {
      const res = await invoke("uninstall_app", { desktop: app.desktop });
      toast(tr(res.message), res.success ? "ok" : "err");
      logLine("\n" + res.details.map(tr).join("\n"));
    } catch (e) {
      toast(tr(e), "err");
    }
    loadApps();
  }

  // ------------------------------- Reglages
  function renderConfig() {
    $("tgConfirm").classList.toggle("on", !!state.config.confirm_before_install);
    $("tgLog").classList.toggle("on", !!state.config.open_log_automatically);
    $("prefScope").value = state.config.preferred_scope || "user";
    $("tgUpdate").classList.toggle("on", !!state.config.check_update);
    $("updateSource").value = state.config.update_source || "";
    $("updateFreq").value = state.config.update_frequency || "weekly";
  }

  async function saveSettings() {
    state.config.confirm_before_install = $("tgConfirm").classList.contains("on");
    state.config.open_log_automatically = $("tgLog").classList.contains("on");
    state.config.preferred_scope = $("prefScope").value;
    state.config.check_update = $("tgUpdate").classList.contains("on");
    state.config.update_source = $("updateSource").value;
    state.config.update_frequency = $("updateFreq").value;
    try {
      await invoke("save_config", { config: state.config });
      toast(t("toast_settings"), "ok");
    } catch (e) {
      toast(tr(e), "err");
    }
  }

  // ------------------------------- Mise à jour
  const freqDays = { daily: 1, weekly: 7, monthly: 30 };

  function parseVersion(v) {
    return (v || "").replace(/^v/, "").split(".").map(Number);
  }
  function isNewer(a, b) {
    const pa = parseVersion(a), pb = parseVersion(b);
    for (let i = 0; i < Math.max(pa.length, pb.length); i++) {
      const x = pa[i] || 0, y = pb[i] || 0;
      if (x > y) return true;
      if (x < y) return false;
    }
    return false;
  }

  async function checkForUpdate(force = false) {
    if (!state.config.check_update) return;
    const freq = state.config.update_frequency || "weekly";
    if (freq === "never") return;
    if (!force && state.last_update_check) {
      const days = (Date.now() - new Date(state.last_update_check).getTime()) / 86400000;
      if (days < (freqDays[freq] || 7)) return;
    }
    let source = (state.config.update_source || "").trim();
    if (!source) return;
    // Ancienne valeur par défaut (page HTML) -> API GitHub.
    source = source.replace(
      /^https:\/\/github\.com\/([^/]+)\/([^/]+)\/releases(\/.*)?$/,
      "https://api.github.com/repos/$1/$2/releases/latest"
    );
    try {
      const res = await fetch(source);
      if (!res.ok) return;
      const data = await res.json();
      const tag = data.tag_name || data.name || "";
      const url = data.html_url || source;
      const body = data.body || "";
      if (!tag) return;
      state.last_update_check = new Date().toISOString();
      if (isNewer(tag, APP_VERSION)) {
        showUpdateModal(tag, body, url, source);
      }
    } catch (_) {}
  }

  function showUpdateModal(tag, body, url, apiSource) {
    $("updateVersion").textContent = t("update_current_version", { tag, current: APP_VERSION });
    $("updateChangelog").textContent = body || t("update_no_changelog");
    const back = $("updateModalBack");
    back.classList.add("show");
    const close = () => back.classList.remove("show");
    $("updateSkip").onclick = () => close();
    $("updateInstall").textContent = t("update_modal_install", { version: tag.replace(/^v/, "") });
    $("updateInstall").onclick = async () => {
      close();
      try {
        const apiUrl = apiSource || "https://api.github.com/repos/Estemobs/Clickpart/releases/latest";
        await invoke("update_app", { apiUrl });
        toast(t("toast_update_success"), "ok");
      } catch (e) {
        toast(t("toast_update_fail") + tr(e), "err");
      }
    };
    back.onclick = (e) => { if (e.target === back) close(); };
  }

  // ------------------------------- Systeme
  async function loadSystem() {
    try {
      const sys = await invoke("system_info");
      state.system = sys;
      $("sysInfo").innerHTML = `<b>${sys.distro}</b><br>${t("kernel")} ${sys.kernel}`;
      const tools = sys.tools.map((t) =>
        `<span style="color:${t.available ? "var(--ok)" : "var(--err)"}">${t.available ? "●" : "○"} ${t.name}</span>`
      ).join(" &nbsp; ");
      $("toolsList").innerHTML = tools;
    } catch (e) {
      $("sysInfo").textContent = t("system_unknown");
    }
  }

  // ------------------------------- Events
  $("drop").addEventListener("click", pickFile);
  $("clearBtn").addEventListener("click", resetFile);
  $("installBtn").addEventListener("click", doInstall);
  $("clearLogBtn").addEventListener("click", clearLog);
  $("refreshAppsBtn").addEventListener("click", loadApps);
  $("saveSettings").addEventListener("click", saveSettings);
  $("clearHistoryBtn").addEventListener("click", async () => {
    try { await invoke("clear_history"); state.history = []; renderHistory(); toast(t("toast_history_cleared")); }
    catch (e) { toast(tr(e), "err"); }
  });
  $("tgConfirm").addEventListener("click", () => $("tgConfirm").classList.toggle("on"));
  $("tgLog").addEventListener("click", () => $("tgLog").classList.toggle("on"));
  $("tgUpdate").addEventListener("click", () => $("tgUpdate").classList.toggle("on"));

  // Drag & drop natif Tauri
  if (T.webview && T.webview.getCurrentWebview) {
    T.webview.getCurrentWebview().onDragDropEvent((event) => {
      const p = event.payload;
      if (p.type === "over" || p.type === "enter") $("drop").classList.add("hover");
      else if (p.type === "leave") $("drop").classList.remove("hover");
      else if (p.type === "drop" && p.paths && p.paths.length) {
        $("drop").classList.remove("hover");
        loadFile(p.paths[0]);
      }
    });
  }

  listen("install-log", (event) => {
    const { stream, line } = event.payload;
    logLine(line, stream);
  });
  listen("install-phase", (event) => {
    const message = tr(event.payload);
    setStatus(message, "run");
    logLine("▶ " + message, "phase");
  });
  listen("install-progress", (event) => {
    const bar = $("installProgress");
    bar.max = 100;
    bar.value = event.payload;
  });

  // ------------------------------- Init
  (async function init() {
    try { state.config = await invoke("get_config"); } catch (_) {}
    renderConfig();
    await loadSystem();
    await loadHistory();
    await loadApps();
    try {
      const self = await invoke("uninstalled_self");
      if (self) {
        $("selfInstall").style.display = "";
        $("selfInstallBtn").onclick = () => {
          document.querySelector('[data-view="install"]').click();
          loadFile(self);
        };
      }
    } catch (_) {}
    await checkForUpdate();
    try {
      const startup = await invoke("startup_file");
      if (startup) loadFile(startup);
    } catch (_) {}
  })();
})();
