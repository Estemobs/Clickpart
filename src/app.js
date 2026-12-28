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
    },
  };

  const LANG = (navigator.language || "fr").startsWith("fr") ? "fr" : "en";

  function t(key, params = {}) {
    return TR[LANG][key].replace(/\{(\w+)\}/g, (_, name) => params[name]);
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
    const u = ["o", "Ko", "Mo", "Go"];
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
      toast(t("toast_filepicker_error") + e, "err");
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
      toast(String(e), "err");
    }
  }

  function renderFile(info) {
    $("fileCard").style.display = "block";
    $("fileIco").textContent = icons[info.format] || "📄";
    $("fileName").textContent = info.name;
    $("fileMeta").textContent = `${fmtSize(info.size)} · ${info.path}`;
    const badge = $("fileBadge");
    badge.textContent = info.label;
    badge.className = "badge" + (info.supported ? "" : " err");
    $("fileDesc").textContent = info.description;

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
      $("modalText").textContent = `${info.label} — ${info.name}. ${info.needs_root ? t("confirm_root") : t("confirm_user")}`;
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
        logLine("\n✔ " + res.message, "phase");
      } else {
        setStatus(t("status_failure"), "err");
        toast(res.message, "err");
        logLine("\n✖ " + res.message, "phase");
      }
      if (res.details) logLine(res.details, "stdout");
    } catch (e) {
      setStatus(t("status_failure"), "err");
      toast(String(e), "err");
      logLine("\n✖ " + e, "phase");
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
      row.querySelector(".h-msg").textContent = e.message;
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
      toast(res.message, res.success ? "ok" : "err");
      if (res.details) logLine("\n" + res.details, "stdout");
    } catch (e) {
      toast(String(e), "err");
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
      toast(String(e), "err");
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
        toast(t("toast_update_fail") + e, "err");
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
    catch (e) { toast(String(e), "err"); }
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
  listen("install-phase", (event) => setStatus(event.payload, "run"));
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
