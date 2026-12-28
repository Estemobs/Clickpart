#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::fs;
use std::io::{BufRead, BufReader, Read, Write};
use std::os::unix::fs::{MetadataExt, PermissionsExt};
use std::path::{Component, Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tauri::{AppHandle, Emitter};

// ---------------------------------------------------------------------------
// Modeles partages avec le frontend
// ---------------------------------------------------------------------------

/// A message for the user: the frontend looks `key` up in its translations
/// (`TR` in `src/app.js`) and fills the `{placeholders}` with `params`.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Msg {
    pub key: String,
    #[serde(default)]
    pub params: BTreeMap<String, String>,
}

/// `msg!("key", name = value, …)`; a test checks that every key is translated.
macro_rules! msg {
    ($key:literal $(, $name:ident = $value:expr)* $(,)?) => {
        Msg {
            key: $key.to_string(),
            params: BTreeMap::from([$((stringify!($name).to_string(), $value.to_string())),*]),
        }
    };
}

/// Text that cannot be translated: a tool's output, a system error.
fn raw(text: impl ToString) -> Msg {
    msg!("raw", text = text)
}

#[derive(Serialize, Clone, Debug)]
pub struct FileInfo {
    pub path: String,
    pub name: String,
    pub size: u64,
    pub format: String,
    pub label: Msg,
    pub description: Msg,
    pub needs_root: bool,
    pub supported: bool,
    pub distro_compatible: bool,
    pub distro_notes: Option<Msg>,
}

#[derive(Serialize, Clone, Debug)]
pub struct InstallResult {
    pub success: bool,
    pub message: Msg,
    /// Shown one after the other in the log.
    pub details: Vec<Msg>,
}

#[derive(Serialize, Clone, Debug)]
pub struct InstalledApp {
    pub name: String,
    pub exec: String,
    pub desktop: String,
    pub location: String,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct HistoryEntry {
    pub timestamp: String,
    pub file: String,
    pub format: String,
    pub status: String,
    /// Plain text written by versions up to 0.8.0, empty since. It stays because
    /// those versions would drop the whole history without it.
    #[serde(default)]
    pub message: String,
    #[serde(default)]
    pub msg: Option<Msg>,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Config {
    pub confirm_before_install: bool,
    pub open_log_automatically: bool,
    pub preferred_scope: String,
    #[serde(default)]
    pub check_update: bool,
    #[serde(default)]
    pub update_frequency: String,
    #[serde(default)]
    pub update_source: String,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            confirm_before_install: true,
            open_log_automatically: true,
            preferred_scope: "user".into(),
            check_update: true,
            update_frequency: "weekly".into(),
            update_source: "https://api.github.com/repos/Estemobs/Clickpart/releases/latest".into(),
        }
    }
}

#[derive(Serialize, Clone, Debug)]
struct LogLine {
    stream: String,
    line: String,
}

#[derive(Serialize, Clone, Debug)]
pub struct ToolInfo {
    pub name: String,
    pub available: bool,
    pub relevant: bool,
}

#[derive(Serialize, Clone, Debug)]
pub struct SystemInfo {
    pub distro: String,
    pub distro_family: String,
    pub kernel: String,
    pub tools: Vec<ToolInfo>,
}

// ---------------------------------------------------------------------------
// Helpers chemins / environnement
// ---------------------------------------------------------------------------

fn home() -> PathBuf {
    PathBuf::from(std::env::var("HOME").unwrap_or_else(|_| "/tmp".into()))
}

fn xdg_dir(var: &str, fallback: &str) -> PathBuf {
    match std::env::var(var) {
        Ok(v) if !v.is_empty() => PathBuf::from(v),
        _ => home().join(fallback),
    }
}

fn config_file() -> PathBuf {
    xdg_dir("XDG_CONFIG_HOME", ".config")
        .join("clickpart")
        .join("config.json")
}

fn history_file() -> PathBuf {
    xdg_dir("XDG_STATE_HOME", ".local/state")
        .join("clickpart")
        .join("history.json")
}

fn applications_dir() -> PathBuf {
    xdg_dir("XDG_DATA_HOME", ".local/share").join("applications")
}

fn icons_dir() -> PathBuf {
    xdg_dir("XDG_DATA_HOME", ".local/share")
        .join("icons")
        .join("hicolor")
        .join("256x256")
        .join("apps")
}

fn has_cmd(name: &str) -> bool {
    if let Ok(path) = std::env::var("PATH") {
        for dir in path.split(':') {
            let candidate = Path::new(dir).join(name);
            if candidate.is_file() {
                if let Ok(meta) = fs::metadata(&candidate) {
                    if meta.permissions().mode() & 0o111 != 0 {
                        return true;
                    }
                }
            }
        }
    }
    false
}

fn sanitize(name: &str) -> String {
    name.chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '.' || c == '-' || c == '_' || c == '+' {
                c
            } else {
                '_'
            }
        })
        .collect()
}

fn shell_quote(s: &str) -> String {
    format!("'{}'", s.replace('\'', "'\\''"))
}

// ---------------------------------------------------------------------------
// Execution de processus avec streaming
// ---------------------------------------------------------------------------

/// Extracts the last percentage (0-100) printed on a line, as pacman, flatpak,
/// curl or tar show it (`[####] 42%`, `Installing… 7.5%`).
fn parse_percent(line: &str) -> Option<u8> {
    let bytes = line.as_bytes();
    let mut found = None;
    for (i, &b) in bytes.iter().enumerate() {
        if b != b'%' {
            continue;
        }
        let mut start = i;
        while start > 0 && (bytes[start - 1].is_ascii_digit() || bytes[start - 1] == b'.' || bytes[start - 1] == b',') {
            start -= 1;
        }
        let number = line[start..i].replace(',', ".");
        if let Ok(value) = number.trim_start_matches('.').parse::<f32>() {
            if (0.0..=100.0).contains(&value) {
                found = Some(value.round() as u8);
            }
        }
    }
    found
}

fn pump<R: Read>(reader: R, stream: &'static str, app: &AppHandle, tail: Arc<Mutex<Vec<String>>>) {
    let mut buffered = BufReader::new(reader);
    // Progress bars (pacman, curl, flatpak) redraw with `\r`, so both `\r`
    // and `\n` end a line; otherwise percentages only arrive at the very end.
    for_each_line(&mut buffered, |l| {
        if let Some(percent) = parse_percent(&l) {
            let _ = app.emit("install-progress", percent);
        }
        let _ = app.emit(
            "install-log",
            LogLine {
                stream: stream.to_string(),
                line: l.clone(),
            },
        );
        if let Ok(mut t) = tail.lock() {
            t.push(l);
            if t.len() > 80 {
                t.remove(0);
            }
        }
    });
}

/// Calls `f` for every non-empty line of `reader`, splitting on `\n` or `\r`.
fn for_each_line<R: BufRead>(reader: &mut R, mut f: impl FnMut(String)) {
    let mut current = Vec::new();
    loop {
        let (consumed, done) = match reader.fill_buf() {
            Ok([]) => (0, true),
            Ok(chunk) => {
                for &b in chunk {
                    if b == b'\n' || b == b'\r' {
                        if !current.is_empty() {
                            f(String::from_utf8_lossy(&current).into_owned());
                            current.clear();
                        }
                    } else {
                        current.push(b);
                    }
                }
                (chunk.len(), false)
            }
            Err(e) if e.kind() == std::io::ErrorKind::Interrupted => (0, false),
            Err(_) => (0, true),
        };
        if done {
            break;
        }
        reader.consume(consumed);
    }
    if !current.is_empty() {
        f(String::from_utf8_lossy(&current).into_owned());
    }
}

fn phase(app: &AppHandle, message: Msg) {
    let _ = app.emit("install-phase", message);
}

fn run_stream(
    app: &AppHandle,
    program: &str,
    args: &[String],
    cwd: Option<&Path>,
) -> Result<(i32, String), Msg> {
    let mut cmd = Command::new(program);
    cmd.args(args)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .stdin(Stdio::null());
    if let Some(dir) = cwd {
        cmd.current_dir(dir);
    }

    let _ = app.emit(
        "install-log",
        LogLine {
            stream: "cmd".into(),
            line: format!("$ {} {}", program, args.join(" ")),
        },
    );

    let mut child = cmd
        .spawn()
        .map_err(|e| msg!("err_spawn", program = program, error = e))?;

    let stdout = child.stdout.take();
    let stderr = child.stderr.take();
    let tail = Arc::new(Mutex::new(Vec::new()));

    let mut handles = Vec::new();
    if let Some(out) = stdout {
        let t = tail.clone();
        let a = app.clone();
        handles.push(std::thread::spawn(move || pump(out, "stdout", &a, t)));
    }
    if let Some(err) = stderr {
        let t = tail.clone();
        let a = app.clone();
        handles.push(std::thread::spawn(move || pump(err, "stderr", &a, t)));
    }

    let status = child
        .wait()
        .map_err(|e| msg!("err_wait", program = program, error = e))?;

    for h in handles {
        let _ = h.join();
    }

    let code = status.code().unwrap_or(-1);
    let text = tail
        .lock()
        .map(|t| t.join("\n"))
        .unwrap_or_else(|_| String::new());

    Ok((code, text))
}

fn spawn_detached(program: &str, args: &[String]) -> Result<(), Msg> {
    Command::new(program)
        .args(args)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .stdin(Stdio::null())
        .spawn()
        .map(|_| ())
        .map_err(|e| msg!("err_spawn", program = program, error = e))
}

// ---------------------------------------------------------------------------
// Detection de format avec compatibilité par distribution
// ---------------------------------------------------------------------------

fn detect_inner(path: &str, is_arch: bool, is_debian: bool, is_fedora: bool) -> Result<FileInfo, Msg> {
    let p = Path::new(path);
    let meta = fs::metadata(p).map_err(|e| msg!("err_file_not_found", error = e))?;
    let name = p
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_else(|| path.to_string());

    let lower = name.to_lowercase();
    let is_dir = meta.is_dir();

    let (format, label, description, needs_root, supported, compatible, notes) = if is_dir {
        if p.join("PKGBUILD").is_file() {
            (
                "pkgbuild",
                msg!("label_pkgbuild_dir"),
                msg!("desc_pkgbuild"),
                true,
                true,
                is_arch,
                if is_arch { None } else { Some(msg!("note_arch_only")) },
            )
        } else {
            (
                "unknown",
                msg!("label_dir"),
                msg!("desc_dir"),
                false,
                false,
                false,
                None,
            )
        }
    } else if lower == "pkgbuild" || lower.starts_with("pkgbuild") {
        (
            "pkgbuild",
            msg!("label_pkgbuild"),
            msg!("desc_pkgbuild"),
            true,
            true,
            is_arch,
            if is_arch { None } else { Some(msg!("note_arch_only")) },
        )
    } else if lower.ends_with(".pkg.tar.zst")
        || lower.ends_with(".pkg.tar.xz")
        || lower.ends_with(".pkg.tar.gz")
        || lower.ends_with(".pkg.tar.bz2")
        || lower.ends_with(".pkg.tar.lz4")
        || lower.ends_with(".pkg.tar.lzo")
    {
        (
            "pacman",
            msg!("label_pacman"),
            msg!("desc_pacman"),
            true,
            true,
            is_arch,
            if is_arch { None } else { Some(msg!("note_arch_only")) },
        )
    } else if lower.ends_with(".appimage") {
        (
            "appimage",
            msg!("label_appimage"),
            msg!("desc_appimage"),
            false,
            true,
            true,
            None,
        )
    } else if lower.ends_with(".flatpakref") {
        (
            "flatpakref",
            msg!("label_flatpakref"),
            msg!("desc_flatpakref"),
            false,
            true,
            true,
            None,
        )
    } else if lower.ends_with(".flatpak") {
        (
            "flatpak",
            msg!("label_flatpak"),
            msg!("desc_flatpak"),
            false,
            true,
            true,
            None,
        )
    } else if lower.ends_with(".shell-extension.zip") {
        (
            "gnome-extension",
            msg!("label_gnome_extension"),
            msg!("desc_gnome_extension"),
            false,
            true,
            true,
            None,
        )
    } else if lower.ends_with(".tar.zst")
        || lower.ends_with(".tar.xz")
        || lower.ends_with(".tar.gz")
        || lower.ends_with(".tar.bz2")
        || lower.ends_with(".tgz")
        || lower.ends_with(".tbz2")
        || lower.ends_with(".txz")
        || lower.ends_with(".tar")
        || lower.ends_with(".zip")
        || lower.ends_with(".7z")
    {
        (
            "archive",
            msg!("label_archive"),
            msg!("desc_archive"),
            false,
            true,
            true,
            None,
        )
    } else if lower.ends_with(".jar") {
        (
            "jar",
            msg!("label_jar"),
            msg!("desc_jar"),
            false,
            true,
            true,
            None,
        )
    } else if lower.ends_with(".vsix") {
        (
            "vsix",
            msg!("label_vsix"),
            msg!("desc_vsix"),
            false,
            true,
            true,
            None,
        )
    } else if lower.ends_with(".run") {
        (
            "run",
            msg!("label_run"),
            msg!("desc_run"),
            true,
            false,
            true,
            Some(msg!("note_manual")),
        )
    } else if lower.ends_with(".exe") || lower.ends_with(".msi") {
        (
            "windows",
            msg!("label_windows"),
            msg!("desc_windows"),
            false,
            true,
            true,
            None,
        )
    } else if lower.ends_with(".deb") {
        (
            "deb",
            msg!("label_deb"),
            msg!("desc_deb"),
            true,
            false,
            is_debian,
            if is_debian { None } else { Some(msg!("note_debian_only")) },
        )
    } else if lower.ends_with(".rpm") {
        (
            "rpm",
            msg!("label_rpm"),
            msg!("desc_rpm"),
            true,
            false,
            is_fedora,
            if is_fedora { None } else { Some(msg!("note_fedora_only")) },
        )
    } else if lower.ends_with(".snap") {
        let usable = is_debian || has_cmd("snap");
        (
            "snap",
            msg!("label_snap"),
            if usable {
                msg!("desc_snap")
            } else {
                msg!("desc_snap_missing")
            },
            true,
            usable,
            usable,
            if usable { None } else { Some(msg!("note_snapd_missing")) },
        )
    } else {
        (
            "unknown",
            msg!("label_unknown"),
            msg!("desc_unknown"),
            false,
            false,
            false,
            None,
        )
    };

    Ok(FileInfo {
        path: p.to_string_lossy().to_string(),
        name,
        size: if is_dir { 0 } else { meta.len() },
        format: format.into(),
        label,
        description,
        needs_root,
        supported,
        distro_compatible: compatible,
        distro_notes: notes,
    })
}

#[tauri::command]
fn detect_format(path: String) -> Result<FileInfo, Msg> {
    let distro_raw = fs::read_to_string("/etc/os-release")
        .ok()
        .and_then(|s| {
            s.lines()
                .find(|l| l.starts_with("PRETTY_NAME="))
                .map(|l| l.trim_start_matches("PRETTY_NAME=").trim_matches('"').to_string())
        })
        .unwrap_or_else(|| "Linux".into());

    let id_like = fs::read_to_string("/etc/os-release")
        .ok()
        .and_then(|s| {
            s.lines()
                .find(|l| l.starts_with("ID_LIKE=") || l.starts_with("ID="))
                .map(|l| l.split('=').nth(1).unwrap_or("").trim_matches('"').to_lowercase())
        })
        .unwrap_or_default();

    let is_arch = distro_raw.to_lowercase().contains("arch")
        || distro_raw.to_lowercase().contains("cachyos")
        || distro_raw.to_lowercase().contains("endeavour")
        || distro_raw.to_lowercase().contains("manjaro")
        || distro_raw.to_lowercase().contains("garuda")
        || id_like.contains("arch");

    let is_debian = distro_raw.to_lowercase().contains("debian")
        || distro_raw.to_lowercase().contains("ubuntu")
        || distro_raw.to_lowercase().contains("mint")
        || distro_raw.to_lowercase().contains("kali")
        || id_like.contains("debian");

    let is_fedora = distro_raw.to_lowercase().contains("fedora")
        || distro_raw.to_lowercase().contains("rhel")
        || distro_raw.to_lowercase().contains("centos")
        || id_like.contains("fedora") || id_like.contains("rhel");

    detect_inner(&path, is_arch, is_debian, is_fedora)
}

#[tauri::command]
fn startup_file() -> Option<String> {
    std::env::args().skip(1).find(|arg| !arg.starts_with('-'))
}

/// The AppImage Clickpart runs from, unless it is already in ~/.local/bin.
/// Installing it like any other AppImage adds the menu entry and the MIME types.
#[tauri::command]
fn uninstalled_self() -> Option<String> {
    // Inherited from another AppImage (a terminal, a file manager) otherwise
    let mounted = fs::canonicalize(std::env::var_os("APPDIR")?).ok()?;
    if !std::env::current_exe().ok()?.starts_with(mounted) {
        return None;
    }
    let appimage = fs::canonicalize(std::env::var_os("APPIMAGE")?).ok()?;
    let installed = fs::canonicalize(home().join(".local/bin")).is_ok_and(|bin| appimage.starts_with(bin));
    (!installed).then(|| appimage.to_string_lossy().to_string())
}

/// Copies `src` to `dest`, except onto itself: that would empty the file.
fn copy_unless_same(src: &Path, dest: &Path) -> std::io::Result<()> {
    if let (Ok(a), Ok(b)) = (fs::metadata(src), fs::metadata(dest)) {
        if (a.dev(), a.ino()) == (b.dev(), b.ino()) {
            return Ok(());
        }
    }
    fs::copy(src, dest).map(|_| ())
}

#[tauri::command]
fn system_info() -> SystemInfo {
    let distro_raw = fs::read_to_string("/etc/os-release")
        .ok()
        .and_then(|s| {
            s.lines()
                .find(|l| l.starts_with("PRETTY_NAME="))
                .map(|l| l.trim_start_matches("PRETTY_NAME=").trim_matches('"').to_string())
        })
        .unwrap_or_else(|| "Linux".into());

    let id_like = fs::read_to_string("/etc/os-release")
        .ok()
        .and_then(|s| {
            s.lines()
                .find(|l| l.starts_with("ID_LIKE=") || l.starts_with("ID="))
                .map(|l| l.split('=').nth(1).unwrap_or("").trim_matches('"').to_lowercase())
        })
        .unwrap_or_default();

    let is_arch = distro_raw.to_lowercase().contains("arch")
        || distro_raw.to_lowercase().contains("cachyos")
        || distro_raw.to_lowercase().contains("endeavour")
        || distro_raw.to_lowercase().contains("manjaro")
        || distro_raw.to_lowercase().contains("garuda")
        || id_like.contains("arch");

    let is_debian = distro_raw.to_lowercase().contains("debian")
        || distro_raw.to_lowercase().contains("ubuntu")
        || distro_raw.to_lowercase().contains("mint")
        || distro_raw.to_lowercase().contains("kali")
        || id_like.contains("debian");

    let is_fedora = distro_raw.to_lowercase().contains("fedora")
        || distro_raw.to_lowercase().contains("rhel")
        || distro_raw.to_lowercase().contains("centos")
        || id_like.contains("fedora") || id_like.contains("rhel");

    let kernel = fs::read_to_string("/proc/sys/kernel/osrelease")
        .map(|s| s.trim().to_string())
        .unwrap_or_default();

    let tools = [
        ("pacman", is_arch),
        ("pkexec", true),
        ("flatpak", true),
        ("makepkg", is_arch),
        ("wine", true),
        ("java", true),
        ("code", true),
        ("gnome-extensions", true),
        ("tar", true),
        ("unzip", true),
        ("7z", true),
        ("xdg-open", true),
        ("apt", is_debian),
        ("dnf", is_fedora),
        ("rpm", is_fedora || is_debian),
        ("snap", is_debian),
        ("zypper", false),
    ]
    .iter()
    .map(|(t, relevant)| ToolInfo {
        name: (*t).to_string(),
        available: if *relevant { has_cmd(t) } else { false },
        relevant: *relevant,
    })
    .collect();

    SystemInfo {
        distro: distro_raw,
        distro_family: if is_arch { "arch".into() } else if is_debian { "debian".into() } else if is_fedora { "fedora".into() } else { "other".into() },
        kernel,
        tools,
    }
}

// ---------------------------------------------------------------------------
// Applications installées par Clickpart (~/.local) et désinstallation
// ---------------------------------------------------------------------------

fn desktop_field(content: &str, key: &str) -> Option<String> {
    content
        .lines()
        .find_map(|l| l.strip_prefix(key).map(|v| v.trim().to_string()))
}

fn exec_program(exec: &str) -> Option<String> {
    let s = exec.trim();
    let first = if let Some(rest) = s.strip_prefix('"') {
        rest.split_once('"')?.0
    } else if let Some(rest) = s.strip_prefix('\'') {
        rest.split_once('\'')?.0
    } else {
        s.split_once(char::is_whitespace).map(|(f, _)| f).unwrap_or(s)
    };
    if first.is_empty() {
        None
    } else {
        Some(first.to_string())
    }
}

// Cible supprimable : uniquement ~/.local/bin (fichier) ou ~/.local/opt/<app>.
fn confined_target(exec: &Path, opt: &Path, bin: &Path) -> Option<PathBuf> {
    if exec.starts_with(bin) && exec.is_file() {
        return Some(exec.to_path_buf());
    }
    if let Ok(rel) = exec.strip_prefix(opt) {
        let dir = opt.join(rel.components().next()?.as_os_str());
        if dir != opt && dir.is_dir() {
            return Some(dir);
        }
    }
    None
}

fn remove_path(path: &Path, removed: &mut Vec<String>, failed: &mut Vec<String>) {
    if !path.exists() {
        return;
    }
    let result = if path.is_dir() {
        fs::remove_dir_all(path)
    } else {
        fs::remove_file(path)
    };
    match result {
        Ok(_) => removed.push(path.display().to_string()),
        Err(e) => failed.push(format!("{} : {}", path.display(), e)),
    }
}

#[tauri::command]
fn list_installed() -> Vec<InstalledApp> {
    let opt = home().join(".local/opt");
    let bin = home().join(".local/bin");
    let mut apps = Vec::new();
    let entries = match fs::read_dir(applications_dir()) {
        Ok(e) => e,
        Err(_) => return apps,
    };
    for entry in entries.flatten() {
        let desktop = entry.path();
        if desktop.extension().map(|e| e != "desktop").unwrap_or(true) {
            continue;
        }
        let content = match fs::read_to_string(&desktop) {
            Ok(c) => c,
            Err(_) => continue,
        };
        let exec = match desktop_field(&content, "Exec=").and_then(|v| exec_program(&v)) {
            Some(e) => PathBuf::from(e),
            None => continue,
        };
        let location = match confined_target(&exec, &opt, &bin) {
            Some(l) => l,
            None => continue,
        };
        let name = desktop_field(&content, "Name=").unwrap_or_else(|| {
            desktop
                .file_stem()
                .map(|s| s.to_string_lossy().to_string())
                .unwrap_or_default()
        });
        apps.push(InstalledApp {
            name,
            exec: exec.to_string_lossy().to_string(),
            desktop: desktop.to_string_lossy().to_string(),
            location: location.to_string_lossy().to_string(),
        });
    }
    apps.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    apps
}

#[tauri::command]
fn uninstall_app(desktop: String) -> Result<InstallResult, Msg> {
    let entry = PathBuf::from(&desktop);
    if entry.parent() != Some(applications_dir().as_path())
        || entry.extension().map(|e| e != "desktop").unwrap_or(true)
    {
        return Err(msg!("err_menu_entry_path"));
    }
    let content = fs::read_to_string(&entry).map_err(|_| msg!("err_menu_entry_missing"))?;
    let exec = desktop_field(&content, "Exec=")
        .and_then(|v| exec_program(&v))
        .map(PathBuf::from)
        .ok_or_else(|| msg!("err_no_program"))?;
    let target = confined_target(&exec, &home().join(".local/opt"), &home().join(".local/bin"))
        .ok_or_else(|| msg!("err_program_missing"))?;

    let mut removed = Vec::new();
    let mut failed = Vec::new();
    remove_path(&target, &mut removed, &mut failed);

    if let Some(icon) = desktop_field(&content, "Icon=") {
        let icon_path = if icon.starts_with('/') {
            PathBuf::from(&icon)
        } else {
            icons_dir().join(format!("{}.png", icon))
        };
        if icon_path.starts_with(icons_dir()) {
            remove_path(&icon_path, &mut removed, &mut failed);
        }
    }
    remove_path(&entry, &mut removed, &mut failed);
    let _ = Command::new("update-desktop-database")
        .arg(applications_dir())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();

    let name = desktop_field(&content, "Name=").unwrap_or_else(|| {
        entry
            .file_stem()
            .map(|s| s.to_string_lossy().to_string())
            .unwrap_or_else(|| "Application".into())
    });
    let mut details = vec![if removed.is_empty() {
        msg!("removed_nothing")
    } else {
        msg!("removed_files", files = removed.join("\n"))
    }];
    if !failed.is_empty() {
        details.push(msg!("removed_failures", files = failed.join("\n")));
    }
    Ok(InstallResult {
        success: failed.is_empty(),
        message: if failed.is_empty() {
            msg!("uninstalled", name = name)
        } else {
            msg!("uninstalled_partly", name = name)
        },
        details,
    })
}

// ---------------------------------------------------------------------------
// Configuration / historique
// ---------------------------------------------------------------------------

#[tauri::command]
fn get_config() -> Config {
    fs::read_to_string(config_file())
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

#[tauri::command]
fn save_config(config: Config) -> Result<(), Msg> {
    let file = config_file();
    if let Some(parent) = file.parent() {
        fs::create_dir_all(parent).map_err(raw)?;
    }
    let json = serde_json::to_string_pretty(&config).map_err(raw)?;
    fs::write(&file, json).map_err(raw)
}

#[tauri::command]
fn get_history() -> Vec<HistoryEntry> {
    fs::read_to_string(history_file())
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

#[tauri::command]
fn clear_history() -> Result<(), Msg> {
    let file = history_file();
    if file.exists() {
        fs::remove_file(file).map_err(raw)?;
    }
    Ok(())
}

#[tauri::command]
fn open_url(url: String) -> Result<(), Msg> {
    std::process::Command::new("xdg-open")
        .arg(&url)
        .spawn()
        .map(|_| ())
        .map_err(|e| msg!("err_open_url", error = e))
}

/// Telecharge le binaire de la derniere release, remplace l'executable
/// en cours et relance l'application proprement.
#[tauri::command]
fn update_app(api_url: String) -> Result<(), Msg> {
    // En AppImage, current_exe() pointe vers le montage squashfs (lecture seule) :
    // on remplace le fichier .AppImage lui-même via $APPIMAGE.
    let exe = match std::env::var_os("APPIMAGE").map(PathBuf::from) {
        Some(p) if p.is_file() => p,
        _ => std::env::current_exe().map_err(raw)?,
    };
    let exe_dir = exe.parent().ok_or_else(|| msg!("err_exe_dir"))?;

    // Recuperer les infos de la release (pour trouver l'asset a telecharger)
    let release: serde_json::Value = {
        let resp = ureq::get(&api_url)
            .call()
            .map_err(|e| msg!("err_release_api", error = e))?;
        serde_json::from_reader(resp.into_reader()).map_err(raw)?
    };

    let asset = pick_update_asset(&release)?;

    // Empreinte SHA-256 attendue : champ `digest` de l'API GitHub, sinon fichier
    // `<asset>.sha256` publie a cote (Gitea). Sans empreinte, on refuse la mise a jour.
    let expected = match asset.digest {
        Some(d) => d,
        None => {
            let url = asset
                .checksum_url
                .ok_or_else(|| msg!("err_no_checksum"))?;
            let text = ureq::get(&url)
                .call()
                .map_err(|e| msg!("err_checksum_download", error = e))?
                .into_string()
                .map_err(raw)?;
            parse_checksum_file(&text, &asset.name)
                .ok_or_else(|| msg!("err_checksum_unreadable"))?
        }
    };

    // Telecharger le nouveau binaire dans un fichier temporaire (meme dossier pour le rename)
    let temp_name = format!(".clickpart-update-{}", std::process::id());
    let temp_path = exe_dir.join(temp_name);
    let download = (|| -> Result<String, Msg> {
        let resp = ureq::get(&asset.url)
            .call()
            .map_err(|e| msg!("err_download", error = e))?;
        let mut reader = resp.into_reader();
        let mut file = std::fs::File::create(&temp_path).map_err(raw)?;
        let mut hasher = Sha256::new();
        let mut buffer = [0u8; 8192];
        loop {
            match reader.read(&mut buffer) {
                Ok(0) => break,
                Ok(n) => {
                    hasher.update(&buffer[..n]);
                    file.write_all(&buffer[..n]).map_err(raw)?
                }
                Err(e) => return Err(raw(e)),
            }
        }
        file.sync_all().map_err(raw)?;
        Ok(hex(&hasher.finalize()))
    })();
    let actual = match download {
        Ok(h) => h,
        Err(e) => {
            let _ = std::fs::remove_file(&temp_path);
            return Err(e);
        }
    };
    if actual != expected {
        let _ = std::fs::remove_file(&temp_path);
        return Err(msg!("err_checksum_mismatch", expected = expected, actual = actual));
    }
    let _ = std::fs::set_permissions(&temp_path, std::fs::Permissions::from_mode(0o755));

    // Remplacer l'executable en cours (sur Linux, le fichier ouvert reste valide)
    std::fs::rename(&temp_path, &exe).map_err(|e| msg!("err_replace_exe", error = e))?;

    // Relancer la nouvelle version puis fermer l'instance actuelle
    let exe_for_spawn = exe.clone();
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(700));
        let _ = std::process::Command::new(exe_for_spawn).spawn();
        std::thread::sleep(Duration::from_millis(300));
        std::process::exit(0);
    });

    Ok(())
}

struct UpdateAsset {
    name: String,
    url: String,
    /// Empreinte SHA-256 (hex minuscule) fournie directement par l'API.
    digest: Option<String>,
    /// URL d'un fichier `<asset>.sha256` publie dans la meme release.
    checksum_url: Option<String>,
}

fn is_sha256_hex(s: &str) -> bool {
    s.len() == 64 && s.chars().all(|c| c.is_ascii_hexdigit())
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{:02x}", b)).collect()
}

/// Choisit l'AppImage dans la reponse de l'API releases (GitHub ou Gitea)
/// et repere son empreinte SHA-256.
fn pick_update_asset(release: &serde_json::Value) -> Result<UpdateAsset, Msg> {
    let assets = release["assets"]
        .as_array()
        .ok_or_else(|| msg!("err_release_no_asset"))?;
    let asset = assets
        .iter()
        .find(|a| a["name"].as_str().map_or(false, |n| n.ends_with(".AppImage")))
        .ok_or_else(|| msg!("err_release_no_appimage"))?;
    let name = asset["name"].as_str().unwrap_or_default().to_string();
    let url = asset["browser_download_url"]
        .as_str()
        .ok_or_else(|| msg!("err_release_no_url"))?
        .to_string();
    let digest = asset["digest"]
        .as_str()
        .and_then(|d| d.strip_prefix("sha256:"))
        .map(|d| d.to_ascii_lowercase())
        .filter(|d| is_sha256_hex(d));
    let sidecar = format!("{}.sha256", name);
    let checksum_url = assets
        .iter()
        .find(|a| a["name"].as_str() == Some(sidecar.as_str()))
        .and_then(|a| a["browser_download_url"].as_str().map(String::from));
    Ok(UpdateAsset { name, url, digest, checksum_url })
}

/// Lit un fichier au format `sha256sum` (`<hash>  <nom>`) ou un hash seul.
fn parse_checksum_file(text: &str, asset_name: &str) -> Option<String> {
    let lines: Vec<&str> = text.lines().map(str::trim).filter(|l| !l.is_empty()).collect();
    for line in &lines {
        let mut parts = line.split_whitespace();
        let hash = parts.next()?;
        match parts.next() {
            Some(file) if file.trim_start_matches('*') == asset_name => {}
            Some(_) => continue,
            None if lines.len() == 1 => {}
            None => continue,
        }
        if is_sha256_hex(hash) {
            return Some(hash.to_ascii_lowercase());
        }
    }
    None
}

fn now_string() -> String {
    let output = Command::new("date").arg("+%Y-%m-%d %H:%M:%S").output();
    match output {
        Ok(o) => String::from_utf8_lossy(&o.stdout).trim().to_string(),
        Err(_) => "—".into(),
    }
}

fn append_history(entry: HistoryEntry) {
    let file = history_file();
    if let Some(parent) = file.parent() {
        let _ = fs::create_dir_all(parent);
    }
    let mut entries = get_history();
    entries.insert(0, entry);
    entries.truncate(100);
    if let Ok(json) = serde_json::to_string_pretty(&entries) {
        let _ = fs::write(file, json);
    }
}

// ---------------------------------------------------------------------------
// Installeurs
// ---------------------------------------------------------------------------

fn install_pacman(app: &AppHandle, path: &str) -> Result<InstallResult, Msg> {
    if !has_cmd("pkexec") {
        return Err(msg!("err_no_pkexec", command = "sudo pacman -U"));
    }
    phase(app, msg!("phase_auth"));
    let args = vec![
        "pacman".to_string(),
        "-U".to_string(),
        "--noconfirm".to_string(),
        path.to_string(),
    ];
    run_as_admin(app, &args, msg!("done_package"))
}

fn install_snap(app: &AppHandle, path: &str) -> Result<InstallResult, Msg> {
    if !has_cmd("snap") {
        return Err(msg!("err_no_snap"));
    }
    if !has_cmd("pkexec") {
        return Err(msg!("err_no_pkexec", command = "sudo snap install --dangerous"));
    }
    phase(app, msg!("phase_auth"));
    // A local file carries no store signature: snap refuses it without --dangerous
    let args = ["snap", "install", "--dangerous", path].map(String::from);
    run_as_admin(app, &args, msg!("done_snap"))
}

/// Runs `args` through pkexec, which exits with 126 or 127 when the user is not authorized.
fn run_as_admin(app: &AppHandle, args: &[String], success: Msg) -> Result<InstallResult, Msg> {
    let (code, tail) = run_stream(app, "pkexec", args, None)?;
    match code {
        126 | 127 => Err(msg!("err_not_authorized")),
        _ => Ok(InstallResult {
            success: code == 0,
            message: if code == 0 { success } else { msg!("err_exit_code", program = args[0], code = code) },
            details: vec![raw(tail)],
        }),
    }
}

fn install_appimage(app: &AppHandle, path: &str) -> Result<InstallResult, Msg> {
    let src = Path::new(path);
    let name = src
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .ok_or_else(|| msg!("err_file_name"))?;
    let name = sanitize(&name);

    let bin_dir = home().join(".local/bin");
    fs::create_dir_all(&bin_dir).map_err(|e| msg!("err_create_bin", error = e))?;
    let dest = bin_dir.join(&name);

    phase(app, msg!("phase_copy_appimage"));
    copy_unless_same(src, &dest).map_err(|e| msg!("err_copy", error = e))?;
    let mut perms = fs::metadata(&dest)
        .map_err(raw)?
        .permissions();
    perms.set_mode(0o755);
    fs::set_permissions(&dest, perms).map_err(raw)?;

    phase(app, msg!("phase_menu_entry"));
    let stem = dest
        .file_stem()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_else(|| "clickpart-app".into());

    // Read the AppImage's own .desktop entry (name, categories, MIME types)
    // and its icon, which .DirIcon often only points to through a symlink.
    let tmp = std::env::temp_dir().join(format!("clickpart-appimage-{}", std::process::id()));
    let _ = fs::remove_dir_all(&tmp);
    let _ = fs::create_dir_all(&tmp);
    let root = tmp.join("squashfs-root");
    extract_from_appimage(&dest, &tmp, "*.desktop");
    follow_extracted_links(&root, |target| extract_from_appimage(&dest, &tmp, target));
    let embedded = embedded_desktop(&root);
    let icon_name = embedded.as_deref().and_then(|d| desktop_entry_field(d, "Icon="));
    if let Some(icon) = icon_name.as_deref() {
        for pattern in [format!("{}.png", icon), format!("{}.svg", icon), icon.to_string()] {
            extract_from_appimage(&dest, &tmp, &pattern);
        }
    }
    extract_from_appimage(&dest, &tmp, ".DirIcon");
    follow_extracted_links(&root, |target| extract_from_appimage(&dest, &tmp, target));

    let mut icon_value = "application-x-executable".to_string();
    if let Some(found) = find_appimage_icon(&root, icon_name.as_deref()) {
        let ext = icon_extension(&found);
        let _ = fs::create_dir_all(icons_dir());
        let icon_dest = icons_dir().join(format!("{}.{}", stem, ext));
        if fs::copy(&found, &icon_dest).is_ok() {
            icon_value = icon_dest.to_string_lossy().to_string();
        }
    }
    let _ = fs::remove_dir_all(&tmp);

    let desktop = appimage_desktop_entry(embedded.as_deref(), &stem, &dest.to_string_lossy(), &icon_value);
    let apps = applications_dir();
    fs::create_dir_all(&apps).map_err(raw)?;
    let desktop_path = apps.join(format!("{}.desktop", stem));
    fs::write(&desktop_path, desktop).map_err(raw)?;
    let _ = Command::new("update-desktop-database")
        .arg(&apps)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();

    Ok(InstallResult {
        success: true,
        message: msg!("done_appimage", path = dest.display(), entry = desktop_path.display()),
        details: vec![msg!("done_appimage_details", command = shell_quote(&dest.to_string_lossy()))],
    })
}

/// Extracts the entries matching `pattern` from an AppImage into
/// `dir/squashfs-root` (type 2 runtime option); failures are ignored.
fn extract_from_appimage(appimage: &Path, dir: &Path, pattern: &str) -> bool {
    Command::new(appimage)
        .arg("--appimage-extract")
        .arg(pattern)
        .current_dir(dir)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
}

/// The path, relative to the image, that the symlink `link` points to; None if
/// it is absolute or leaves the image. `link` is relative to the image too.
fn link_target_in_image(link: &Path, target: &Path) -> Option<PathBuf> {
    let mut resolved = link.parent()?.to_path_buf();
    for part in target.components() {
        match part {
            Component::Normal(name) => resolved.push(name),
            Component::CurDir => {}
            Component::ParentDir => {
                if !resolved.pop() {
                    return None;
                }
            }
            _ => return None,
        }
    }
    Some(resolved)
}

/// Extracting one file brings a symlink without what it points to, and
/// linuxdeploy images only have symlinks at their root: extracts the missing
/// targets of the root symlinks, through a few levels of links.
fn follow_extracted_links(root: &Path, extract: impl Fn(&str) -> bool) {
    let Ok(entries) = fs::read_dir(root) else { return };
    let links: Vec<PathBuf> = entries.flatten().map(|e| PathBuf::from(e.file_name())).collect();
    for mut link in links {
        for _ in 0..5 {
            let Ok(target) = fs::read_link(root.join(&link)) else { break };
            let Some(next) = link_target_in_image(&link, &target) else { break };
            if fs::symlink_metadata(root.join(&next)).is_err() {
                extract(&next.to_string_lossy());
            }
            link = next;
        }
    }
}

/// The .desktop file at the root of an extracted AppImage, if any. Like the
/// icon, a symlink that leaves the image is ignored.
fn embedded_desktop(root: &Path) -> Option<String> {
    let root = &fs::canonicalize(root).ok()?;
    let mut entries: Vec<PathBuf> = fs::read_dir(root)
        .ok()?
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().map(|e| e == "desktop").unwrap_or(false))
        .collect();
    entries.sort();
    entries
        .into_iter()
        .filter_map(|p| fs::canonicalize(p).ok())
        .filter(|real| real.starts_with(root))
        .find_map(|p| fs::read_to_string(p).ok())
}

/// Finds the icon of an extracted AppImage: the file named by the embedded
/// `Icon=` key, else `.DirIcon`. Symlinks are followed only when the real
/// path stays inside the image, so a crafted AppImage cannot make us copy a
/// host file (`../../.ssh/id_rsa`, `/etc/shadow`) as its icon.
fn find_appimage_icon(root: &Path, icon_name: Option<&str>) -> Option<PathBuf> {
    let root = fs::canonicalize(root).ok()?;
    let inside = |candidate: PathBuf| -> Option<PathBuf> {
        let real = fs::canonicalize(&candidate).ok()?;
        (real.starts_with(&root) && real.is_file()).then_some(real)
    };
    if let Some(name) = icon_name.filter(|n| !n.is_empty() && !n.contains('/')) {
        for candidate in [format!("{}.png", name), format!("{}.svg", name), format!("{}.xpm", name), name.to_string()] {
            if let Some(found) = inside(root.join(candidate)) {
                return Some(found);
            }
        }
    }
    inside(root.join(".DirIcon"))
}

/// Picks the icon file extension from its content (`.DirIcon` or a bare
/// `Icon=` name has none).
fn icon_extension(path: &Path) -> &'static str {
    let mut head = [0u8; 256];
    let n = fs::File::open(path).and_then(|mut f| f.read(&mut head)).unwrap_or(0);
    let head = &head[..n];
    if head.starts_with(b"\x89PNG") {
        "png"
    } else if head.starts_with(b"/* XPM */") {
        "xpm"
    } else if String::from_utf8_lossy(head).contains("<svg") || head.starts_with(b"<?xml") {
        "svg"
    } else {
        "png"
    }
}

/// Value of `key` (e.g. "Name=") in the `[Desktop Entry]` group only, so a
/// `[Desktop Action …]` group cannot provide the name.
fn desktop_entry_field(content: &str, key: &str) -> Option<String> {
    let mut in_entry = false;
    for line in content.lines() {
        let line = line.trim();
        if line.starts_with('[') {
            in_entry = line == "[Desktop Entry]";
            continue;
        }
        if in_entry {
            if let Some(v) = line.strip_prefix(key) {
                return Some(v.trim().to_string());
            }
        }
    }
    None
}

/// Builds the menu entry of an installed AppImage, keeping the name,
/// categories and MIME types declared by the application itself so that
/// "Open with" associations work.
fn appimage_desktop_entry(embedded: Option<&str>, stem: &str, exec: &str, icon: &str) -> String {
    let field = |key: &str| embedded.and_then(|d| desktop_entry_field(d, key)).filter(|v| !v.is_empty());
    let name = field("Name=").unwrap_or_else(|| stem.to_string());
    let categories = field("Categories=").unwrap_or_else(|| "Utility;".to_string());
    // Keep the URL/multi-file field code the application asked for.
    let code = match field("Exec=") {
        Some(e) if e.contains("%U") => "%U",
        Some(e) if e.contains("%u") => "%u",
        Some(e) if e.contains("%F") => "%F",
        _ => "%f",
    };
    let mut entry = format!(
        "[Desktop Entry]\nType=Application\nName={}\nComment=Installed by Clickpart\nComment[fr]=Installé par Clickpart\nExec=\"{}\" {}\nIcon={}\nTerminal=false\nCategories={}\n",
        name, exec, code, icon, categories
    );
    if let Some(mime) = field("MimeType=") {
        entry.push_str(&format!("MimeType={}\n", mime));
    }
    entry
}

fn install_flatpak(app: &AppHandle, path: &str, scope: &str) -> Result<InstallResult, Msg> {
    if !has_cmd("flatpak") {
        return Err(msg!("err_not_found", program = "flatpak"));
    }
    let scope_flag = if scope == "system" { "--system" } else { "--user" };
    phase(app, msg!("phase_flatpak"));
    let args = vec![
        "install".to_string(),
        scope_flag.to_string(),
        "-y".to_string(),
        "--noninteractive".to_string(),
        path.to_string(),
    ];
    let (code, tail) = run_stream(app, "flatpak", &args, None)?;
    if code == 0 {
        Ok(InstallResult {
            success: true,
            message: msg!("done_flatpak"),
            details: vec![raw(tail)],
        })
    } else {
        Ok(InstallResult {
            success: false,
            message: msg!("err_exit_code", program = "flatpak", code = code),
            details: vec![raw(tail)],
        })
    }
}

fn extract_archive(app: &AppHandle, path: &str, dest: &Path) -> Result<(), Msg> {
    let lower = path.to_lowercase();
    let dest_s = dest.to_string_lossy().to_string();

    let result = if lower.ends_with(".zip") {
        if !has_cmd("unzip") {
            return Err(msg!("err_not_found", program = "unzip"));
        }
        run_stream(
            app,
            "unzip",
            &["-o".to_string(), path.to_string(), "-d".to_string(), dest_s],
            None,
        )
    } else if lower.ends_with(".7z") {
        if !has_cmd("7z") {
            return Err(msg!("err_not_found_package", program = "7z", package = "p7zip"));
        }
        run_stream(
            app,
            "7z",
            &["x".to_string(), "-y".to_string(), format!("-o{}", dest_s), path.to_string()],
            None,
        )
    } else {
        run_stream(
            app,
            "tar",
            &[
                "-xf".to_string(),
                path.to_string(),
                "-C".to_string(),
                dest_s,
            ],
            None,
        )
    }?;

    if result.0 == 0 {
        Ok(())
    } else {
        Err(msg!("err_extract", code = result.0, output = result.1))
    }
}

fn find_desktop_file(root: &Path) -> Option<PathBuf> {
    let mut stack = vec![root.to_path_buf()];
    let mut depth = 0;
    while let Some(dir) = stack.pop() {
        depth += 1;
        if depth > 200 {
            break;
        }
        if let Ok(entries) = fs::read_dir(&dir) {
            for entry in entries.flatten() {
                let p = entry.path();                if p.is_dir() {
                    stack.push(p);
                } else if p.extension().map(|e| e == "desktop").unwrap_or(false) {
                    return Some(p);
                }
            }
        }
    }
    None
}

// Heuristique pour les archives sans .desktop : binaire principal à la racine.
fn find_main_executable(root: &Path) -> Option<PathBuf> {
    let hint = root
        .file_name()
        .map(|n| n.to_string_lossy().to_lowercase())
        .unwrap_or_default();
    let mut candidates: Vec<(String, PathBuf)> = Vec::new();
    for entry in fs::read_dir(root).ok()?.flatten() {
        let path = entry.path();
        let name = match path.file_name() {
            Some(n) => n.to_string_lossy().to_string(),
            None => continue,
        };
        let lower = name.to_lowercase();
        let is_exec = entry
            .metadata()
            .map(|m| m.is_file() && m.permissions().mode() & 0o111 != 0)
            .unwrap_or(false);
        if !is_exec
            || name.starts_with('.')
            || lower.starts_with("lib")
            || lower.ends_with(".so")
            || lower.ends_with(".sh")
        {
            continue;
        }
        candidates.push((lower, path));
    }
    // Le nom le plus proche de celui de l'archive, sinon le plus long.
    candidates.sort_by_key(|(lower, _)| (hint.contains(lower), lower.len()));
    candidates.pop().map(|(_, path)| path)
}

fn find_icon(root: &Path) -> Option<PathBuf> {
    let mut stack = vec![(root.to_path_buf(), 0usize)];
    while let Some((dir, depth)) = stack.pop() {
        if depth > 3 {
            continue;
        }
        let entries = match fs::read_dir(&dir) {
            Ok(e) => e,
            Err(_) => continue,
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                stack.push((path, depth + 1));
                continue;
            }
            let ext = path
                .extension()
                .map(|e| e.to_string_lossy().to_lowercase())
                .unwrap_or_default();
            if ["png", "svg", "xpm"].contains(&ext.as_str()) {
                return Some(path);
            }
        }
    }
    None
}

fn write_desktop_entry(name: &str, exec: &Path, icon: &str) -> Result<PathBuf, Msg> {
    let apps = applications_dir();
    fs::create_dir_all(&apps).map_err(raw)?;
    let target = apps.join(format!("{}.desktop", sanitize(name)));
    let content = format!(
        "[Desktop Entry]\nType=Application\nName={}\nComment=Installed by Clickpart\nComment[fr]=Installé par Clickpart\nExec=\"{}\"\nIcon={}\nTerminal=false\nCategories=Utility;\n",
        name,
        exec.to_string_lossy(),
        icon
    );
    fs::write(&target, content).map_err(raw)?;
    let _ = Command::new("update-desktop-database")
        .arg(&apps)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();
    Ok(target)
}

fn install_archive(app: &AppHandle, path: &str) -> Result<InstallResult, Msg> {
    let src = Path::new(path);
    let stem = src
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_else(|| "archive".into());
    let stem = stem
        .split(".tar")
        .next()
        .unwrap_or(&stem)
        .trim_end_matches(".zip")
        .trim_end_matches(".7z")
        .to_string();
    let stem = sanitize(&stem);

    let dest = home().join(".local/opt").join(&stem);
    fs::create_dir_all(&dest).map_err(raw)?;

    phase(app, msg!("phase_extract"));
    extract_archive(app, path, &dest)?;

    let mut menu_entry = None;
    if let Some(desktop) = find_desktop_file(&dest) {
        phase(app, msg!("phase_menu_entry"));
        let apps = applications_dir();
        let _ = fs::create_dir_all(&apps);
        let target = apps.join(
            desktop
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_else(|| format!("{}.desktop", stem)),
        );

        let content = fs::read_to_string(&desktop).unwrap_or_default();
        let mut fixed = String::new();
        for line in content.lines() {
            if let Some(exec) = line.strip_prefix("Exec=") {
                let first = exec.split_whitespace().next().unwrap_or("");
                let candidate = dest.join(first);
                if !first.starts_with('/') && candidate.is_file() {
                    fixed.push_str(&format!(
                        "Exec={} {}\n",
                        shell_quote(&candidate.to_string_lossy()),
                        exec.split_whitespace().skip(1).collect::<Vec<_>>().join(" ")
                    ));
                    continue;
                }
            }
            fixed.push_str(line);
            fixed.push('\n');
        }
        if fs::write(&target, fixed).is_ok() {
            let _ = Command::new("update-desktop-database")
                .arg(&apps)
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .status();
            menu_entry = Some(target);
        }
    }

    if menu_entry.is_none() {
        phase(app, msg!("phase_menu_entry"));
        if let Some(bin) = find_main_executable(&dest) {
            let name = bin
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_else(|| stem.clone());
            let icon = find_icon(&dest)
                .map(|p| p.to_string_lossy().to_string())
                .unwrap_or_else(|| "application-x-executable".into());
            if let Ok(target) = write_desktop_entry(&name, &bin, &icon) {
                menu_entry = Some(target);
            }
        }
    }

    Ok(InstallResult {
        success: true,
        message: msg!("done_archive", path = dest.display()),
        details: vec![match menu_entry {
            Some(entry) => msg!("menu_entry", path = entry.display()),
            None => msg!("no_executable"),
        }],
    })
}

fn install_pkgbuild(app: &AppHandle, path: &str) -> Result<InstallResult, Msg> {
    if !has_cmd("makepkg") {
        return Err(msg!("err_not_found_package", program = "makepkg", package = "base-devel"));
    }
    let p = Path::new(path);
    let dir = if p.is_dir() {
        p.to_path_buf()
    } else {
        p.parent().unwrap_or(Path::new(".")).to_path_buf()
    };
    if !dir.join("PKGBUILD").is_file() {
        return Err(msg!("desc_dir"));
    }

    phase(app, msg!("phase_makepkg"));
    let args = vec!["-s".to_string(), "--noconfirm".to_string(), "--needed".to_string()];
    let (code, tail) = run_stream(app, "makepkg", &args, Some(&dir))?;
    if code != 0 {
        return Ok(InstallResult {
            success: false,
            message: msg!("err_exit_code", program = "makepkg", code = code),
            details: vec![raw(tail)],
        });
    }

    let pkg = fs::read_dir(&dir)
        .ok()
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .filter(|p| {
            p.file_name()
                .map(|n| n.to_string_lossy().contains(".pkg.tar."))
                .unwrap_or(false)
        })
        .max_by_key(|p| fs::metadata(p).and_then(|m| m.modified()).ok());

    let pkg = match pkg {
        Some(p) => p,
        None => {
            return Ok(InstallResult {
                success: false,
                message: msg!("err_no_package_built"),
                details: vec![raw(tail)],
            })
        }
    };

    if !has_cmd("pkexec") {
        return Ok(InstallResult {
            success: true,
            message: msg!("done_built", path = pkg.display()),
            details: vec![msg!("done_built_details", path = shell_quote(&pkg.to_string_lossy()))],
        });
    }

    phase(app, msg!("phase_install_built"));
    let args = vec![
        "pacman".to_string(),
        "-U".to_string(),
        "--noconfirm".to_string(),
        pkg.to_string_lossy().to_string(),
    ];
    let (code, tail2) = run_stream(app, "pkexec", &args, None)?;
    Ok(InstallResult {
        success: code == 0,
        message: if code == 0 {
            msg!("done_built_installed")
        } else {
            msg!("err_exit_code", program = "pacman", code = code)
        },
        details: vec![raw(tail), raw(tail2)],
    })
}

fn launch_jar(app: &AppHandle, path: &str) -> Result<InstallResult, Msg> {
    if !has_cmd("java") {
        return Err(msg!("err_not_found", program = "java"));
    }
    phase(app, msg!("phase_java"));
    spawn_detached("java", &["-jar".to_string(), path.to_string()])?;
    Ok(InstallResult {
        success: true,
        message: msg!("done_java"),
        details: vec![raw(format!("java -jar {}", shell_quote(path)))],
    })
}

fn install_vsix(app: &AppHandle, path: &str) -> Result<InstallResult, Msg> {
    if !has_cmd("code") {
        return Err(msg!("err_not_found", program = "Visual Studio Code (code)"));
    }
    phase(app, msg!("phase_vsix"));
    let args = vec![
        "--install-extension".to_string(),
        path.to_string(),
        "--force".to_string(),
    ];
    let (code, tail) = run_stream(app, "code", &args, None)?;
    Ok(InstallResult {
        success: code == 0,
        message: if code == 0 {
            msg!("done_vsix")
        } else {
            msg!("err_exit_code", program = "code", code = code)
        },
        details: vec![raw(tail)],
    })
}

fn install_gnome_extension(app: &AppHandle, path: &str) -> Result<InstallResult, Msg> {
    if !has_cmd("gnome-extensions") {
        return Err(msg!("err_no_gnome_extensions"));
    }
    phase(app, msg!("phase_gnome_extension"));
    let args = vec!["install".to_string(), "--force".to_string(), path.to_string()];
    let (code, tail) = run_stream(app, "gnome-extensions", &args, None)?;
    Ok(InstallResult {
        success: code == 0,
        // A running shell only discovers new extensions at the next login
        message: if code == 0 {
            msg!("done_gnome_extension")
        } else {
            msg!("err_exit_code", program = "gnome-extensions", code = code)
        },
        details: vec![raw(tail)],
    })
}

fn launch_wine(app: &AppHandle, path: &str) -> Result<InstallResult, Msg> {
    if !has_cmd("wine") {
        return Err(msg!("err_not_found", program = "wine"));
    }
    phase(app, msg!("phase_wine"));
    spawn_detached("wine", &[path.to_string()])?;
    Ok(InstallResult {
        success: true,
        message: msg!("done_wine"),
        details: vec![raw(format!("wine {}", shell_quote(path)))],
    })
}

#[tauri::command]
async fn install(app: AppHandle, path: String, format: String, scope: String) -> Result<InstallResult, Msg> {
    let app_for_task = app.clone();
    let path_for_task = path.clone();
    let format_for_task = format.clone();

    let outcome = tauri::async_runtime::spawn_blocking(move || {
        let app = app_for_task;
        match format_for_task.as_str() {
            "pacman" => install_pacman(&app, &path_for_task),
            "appimage" => install_appimage(&app, &path_for_task),
            "flatpakref" | "flatpak" => install_flatpak(&app, &path_for_task, &scope),
            "archive" => install_archive(&app, &path_for_task),
            "pkgbuild" => install_pkgbuild(&app, &path_for_task),
            "jar" => launch_jar(&app, &path_for_task),
            "vsix" => install_vsix(&app, &path_for_task),
            "gnome-extension" => install_gnome_extension(&app, &path_for_task),
            "windows" => launch_wine(&app, &path_for_task),
            "run" => Err(msg!("err_run_script")),
            "snap" => install_snap(&app, &path_for_task),
            "deb" => Err(msg!("desc_deb")),
            "rpm" => Err(msg!("desc_rpm")),
            _ => Err(msg!("err_unsupported")),
        }
    })
    .await
    .map_err(|e| msg!("err_task", error = e))?;

    let (status, message) = match &outcome {
        Ok(r) if r.success => ("success", r.message.clone()),
        Ok(r) => ("error", r.message.clone()),
        Err(e) => ("error", e.clone()),
    };
    append_history(HistoryEntry {
        timestamp: now_string(),
        file: path.clone(),
        format,
        status: status.into(),
        message: String::new(),
        msg: Some(message),
    });

    outcome
}

// ---------------------------------------------------------------------------
// Entree
// ---------------------------------------------------------------------------

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![
            detect_format,
            startup_file,
            uninstalled_self,
            system_info,
            list_installed,
            uninstall_app,
            install,
            get_config,
            save_config,
            get_history,
            clear_history,
            open_url,
            update_app
        ])
        .run(tauri::generate_context!())
        .expect("Erreur au lancement de Clickpart");
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    fn temp_path(name: &str) -> PathBuf {
        std::env::temp_dir().join(format!("clickpart-test-{}-{}", std::process::id(), name))
    }

    #[test]
    fn sanitize_replaces_unsafe_characters() {
        assert_eq!(sanitize("app image/1.0.AppImage"), "app_image_1.0.AppImage");
        assert_eq!(sanitize("déjà-vu+ok"), "d_j_-vu+ok");
    }

    #[test]
    fn detect_appimage_is_supported() {
        let path = temp_path("sample.AppImage");
        fs::write(&path, b"test").unwrap();

        let info = detect_inner(path.to_str().unwrap(), true, false, false).unwrap();

        assert_eq!(info.format, "appimage");
        assert!(info.supported);
        assert!(!info.needs_root);
        assert_eq!(info.size, 4);
        let _ = fs::remove_file(&path);
    }

    #[test]
    fn detect_deb_is_incompatible_on_arch() {
        let path = temp_path("sample.deb");
        fs::write(&path, b"test").unwrap();

        let info = detect_inner(path.to_str().unwrap(), true, false, false).unwrap();

        assert_eq!(info.format, "deb");
        assert!(!info.supported);
        assert!(!info.distro_compatible);
        assert!(info.distro_notes.is_some());
        let _ = fs::remove_file(&path);
    }

    #[test]
    fn detect_snap_is_installable_on_debian() {
        let path = temp_path("sample.snap");
        fs::write(&path, b"test").unwrap();

        let info = detect_inner(path.to_str().unwrap(), false, true, false).unwrap();

        assert_eq!(info.format, "snap");
        assert!(info.supported && info.distro_compatible && info.needs_root);
        assert!(info.distro_notes.is_none());
        let _ = fs::remove_file(&path);
    }

    #[test]
    fn detect_pkgbuild_directory() {
        let dir = temp_path("pkgbuild-dir");
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("PKGBUILD"), b"pkgname=test").unwrap();

        let info = detect_inner(dir.to_str().unwrap(), true, false, false).unwrap();

        assert_eq!(info.format, "pkgbuild");
        assert!(info.supported);
        assert!(info.needs_root);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn find_main_executable_prefers_name_matching_archive() {
        let dir = temp_path("unigetui-1.0");
        fs::create_dir_all(dir.join("Assets")).unwrap();
        for (name, mode) in [("uniget", 0o755), ("UniGetUI", 0o755), ("libSkiaSharp.so", 0o755), ("readme.txt", 0o644)] {
            let p = dir.join(name);
            fs::write(&p, b"x").unwrap();
            fs::set_permissions(&p, fs::Permissions::from_mode(mode)).unwrap();
        }

        let found = find_main_executable(&dir).unwrap();
        assert_eq!(found.file_name().unwrap(), "UniGetUI");

        fs::remove_file(dir.join("UniGetUI")).unwrap();
        assert_eq!(find_main_executable(&dir).unwrap().file_name().unwrap(), "uniget");
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn find_icon_finds_nested_image() {
        let dir = temp_path("icon-nested");
        fs::create_dir_all(dir.join("Assets")).unwrap();
        fs::write(dir.join("Assets/logo.png"), b"x").unwrap();

        assert_eq!(find_icon(&dir).unwrap(), dir.join("Assets/logo.png"));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn exec_program_handles_quotes_and_field_codes() {
        assert_eq!(
            exec_program("\"/home/u/.local/bin/My App\" %f").as_deref(),
            Some("/home/u/.local/bin/My App")
        );
        assert_eq!(exec_program("'/opt/x/y' --flag").as_deref(), Some("/opt/x/y"));
        assert_eq!(exec_program("/usr/bin/foo --bar").as_deref(), Some("/usr/bin/foo"));
        assert_eq!(desktop_field("[Desktop Entry]\nName=MyApp\n", "Name=").as_deref(), Some("MyApp"));
    }

    #[test]
    fn confined_target_only_allows_clickpart_paths() {
        let root = temp_path("confined");
        let opt = root.join(".local/opt");
        let bin = root.join(".local/bin");
        fs::create_dir_all(opt.join("MyApp")).unwrap();
        fs::create_dir_all(&bin).unwrap();
        let app_bin = bin.join("myapp");
        fs::write(&app_bin, b"x").unwrap();

        assert_eq!(confined_target(&app_bin, &opt, &bin), Some(app_bin));
        assert_eq!(
            confined_target(&opt.join("MyApp/MyApp"), &opt, &bin),
            Some(opt.join("MyApp"))
        );
        assert_eq!(confined_target(Path::new("/usr/bin/ls"), &opt, &bin), None);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn detect_gnome_extension_is_not_a_plain_archive() {
        let dir = std::env::temp_dir().join(format!("clickpart-gnome-ext-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        for (name, expected) in [
            ("demo@example.org.v3.shell-extension.zip", "gnome-extension"),
            ("Demo.Shell-Extension.ZIP", "gnome-extension"),
            ("demo.zip", "archive"),
        ] {
            let file = dir.join(name);
            fs::write(&file, b"x").unwrap();
            let info = detect_inner(&file.to_string_lossy(), true, false, false).unwrap();
            assert_eq!(info.format, expected, "{name}");
            assert!(info.supported && !info.needs_root);
        }
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn own_desktop_entries_declare_the_same_mime_types() {
        let mime = |entry: &str| desktop_field(entry, "MimeType=").unwrap();
        let appimage = include_str!("../../packaging/appimage/org.clickpart.Clickpart.desktop");
        assert_eq!(mime(appimage), mime(include_str!("../../data/clickpart.desktop")));
        // Kept when Clickpart installs its own AppImage, and the file reaches the app
        let entry = appimage_desktop_entry(Some(appimage), "Clickpart", "/x/Clickpart.AppImage", "icon");
        assert!(entry.contains(&mime(appimage)));
        assert!(entry.contains(" %f\n"), "{entry}");
    }

    #[test]
    fn detect_unknown_extension() {
        let path = temp_path("sample.unknown");
        fs::write(&path, b"test").unwrap();

        let info = detect_inner(path.to_str().unwrap(), true, false, false).unwrap();

        assert_eq!(info.format, "unknown");
        assert!(!info.supported);
        let _ = fs::remove_file(&path);
    }

    const H: &str = "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855";

    #[test]
    fn hex_of_empty_sha256() {
        assert_eq!(hex(&Sha256::digest(b"")), H);
    }

    #[test]
    fn pick_asset_uses_github_digest() {
        let release = serde_json::json!({ "assets": [
            { "name": "notes.txt", "browser_download_url": "https://x/notes.txt" },
            { "name": "Clickpart-0.7.0-x86_64.AppImage",
              "browser_download_url": "https://x/app",
              "digest": format!("sha256:{}", H.to_uppercase()) }
        ]});
        let a = pick_update_asset(&release).unwrap();
        assert_eq!(a.url, "https://x/app");
        assert_eq!(a.digest.as_deref(), Some(H));
        assert!(a.checksum_url.is_none());
    }

    #[test]
    fn pick_asset_finds_sidecar_checksum() {
        let release = serde_json::json!({ "assets": [
            { "name": "Clickpart.AppImage", "browser_download_url": "https://x/app" },
            { "name": "Clickpart.AppImage.sha256", "browser_download_url": "https://x/sum" }
        ]});
        let a = pick_update_asset(&release).unwrap();
        assert!(a.digest.is_none());
        assert_eq!(a.checksum_url.as_deref(), Some("https://x/sum"));
    }

    #[test]
    fn pick_asset_never_falls_back_to_other_files() {
        let release = serde_json::json!({ "assets": [
            { "name": "source.tar.gz", "browser_download_url": "https://x/src" },
            { "name": "Clickpart.AppImage.tar.gz", "browser_download_url": "https://x/tgz" }
        ]});
        assert!(pick_update_asset(&release).is_err());
        assert!(pick_update_asset(&serde_json::json!({})).is_err());
    }

    #[test]
    fn pick_asset_ignores_malformed_digest() {
        let release = serde_json::json!({ "assets": [
            { "name": "a.AppImage", "browser_download_url": "u", "digest": "sha256:abc" },
        ]});
        assert!(pick_update_asset(&release).unwrap().digest.is_none());
    }

    #[test]
    fn for_each_line_splits_on_carriage_returns() {
        let mut input = std::io::Cursor::new(b"start\n 10%\r 55%\r100%\r\nlast".to_vec());
        let mut lines = Vec::new();
        for_each_line(&mut input, |l| lines.push(l));
        assert_eq!(lines, vec!["start", " 10%", " 55%", "100%", "last"]);
    }

    #[test]
    fn appimage_entry_keeps_embedded_metadata() {
        let embedded = "[Desktop Entry]\nIcon=superapp\nExec=superapp %U\nCategories=Graphics;\nMimeType=image/png;image/jpeg;\nName=Super App\n\n[Desktop Action new]\nName=New Window\n";
        let entry = appimage_desktop_entry(Some(embedded), "SuperApp-1.0", "/home/u/.local/bin/SuperApp.AppImage", "/icons/s.png");
        assert!(entry.contains("Name=Super App\n"));
        assert!(entry.contains("Categories=Graphics;\n"));
        assert!(entry.contains("MimeType=image/png;image/jpeg;\n"));
        assert!(entry.contains("Icon=/icons/s.png\n"));
        assert!(entry.contains("SuperApp.AppImage\" %U\n"));
        let action_only = "[Desktop Action new]\nName=New Window\n";
        assert!(appimage_desktop_entry(Some(action_only), "Tool", "/bin/t", "i").contains("Name=Tool\n"));

        let bare = appimage_desktop_entry(None, "Tool", "/bin/tool", "application-x-executable");
        assert!(bare.contains("Name=Tool\n") && bare.contains("Categories=Utility;\n"));
        assert!(!bare.contains("MimeType="));
    }

    /// `key: "text",` lines of one language of `TR` in app.js.
    fn translations(lang: &str) -> BTreeMap<&'static str, &'static str> {
        let js = include_str!("../../src/app.js");
        let start = js.find(&format!("\n    {lang}: {{\n")).expect("language in TR");
        js[start + 1..]
            .lines()
            .skip(1)
            .take_while(|l| *l != "    },")
            .filter_map(|l| l.trim().split_once(": "))
            .collect()
    }

    fn placeholders(text: &str) -> BTreeSet<&str> {
        text.split('{').skip(1).filter_map(|p| p.split_once('}')).map(|(name, _)| name).collect()
    }

    #[test]
    fn both_languages_have_the_same_texts() {
        let (fr, en) = (translations("fr"), translations("en"));
        assert!(fr.len() > 100, "only {} texts read", fr.len());
        assert_eq!(fr.keys().collect::<Vec<_>>(), en.keys().collect::<Vec<_>>());
        for (key, text) in &fr {
            assert_eq!(placeholders(text), placeholders(en[key]), "{key}");
        }
    }

    #[test]
    fn every_backend_message_is_translated() {
        let fr = translations("fr");
        let source = include_str!("main.rs").split("#[cfg(test)]").next().unwrap();
        let calls: Vec<&str> = source.split("msg!(\"").skip(1).filter(|c| !c.starts_with("key\"")).collect();
        assert!(calls.len() > 100, "only {} calls read", calls.len());
        for call in calls {
            let (key, rest) = call.split_once('"').unwrap();
            // The call ends at its unmatched closing parenthesis
            let mut depth = 1;
            let end = rest.find(|c| {
                depth += match c {
                    '(' => 1,
                    ')' => -1,
                    _ => 0,
                };
                depth == 0
            });
            let args = &rest[..end.unwrap()];
            let text = fr.get(key).unwrap_or_else(|| panic!("{key} has no translation"));
            for name in placeholders(text) {
                assert!(args.contains(&format!(" {name} = ")), "{key} needs {name}");
            }
        }
    }

    #[test]
    fn history_of_older_versions_is_still_read() {
        let old = r#"{"timestamp":"t","file":"/a","format":"jar","status":"success","message":"Fait."}"#;
        let entry: HistoryEntry = serde_json::from_str(old).unwrap();
        assert_eq!(entry.message, "Fait.");
        assert!(entry.msg.is_none());
        // `message` stays a string for versions up to 0.8.0
        let new = HistoryEntry { msg: Some(msg!("done_java")), message: String::new(), ..entry };
        let json = serde_json::to_value(&new).unwrap();
        assert_eq!(json["message"], "");
        assert_eq!(json["msg"]["key"], "done_java");
    }

    #[test]
    fn version_is_the_same_everywhere() {
        // The update dialog compares APP_VERSION with the latest release tag
        let version = env!("CARGO_PKG_VERSION");
        assert!(include_str!("../../src/app.js").contains(&format!("APP_VERSION = \"{version}\"")));
        assert!(include_str!("../../src/index.html").contains(&format!("Clickpart v{version} ")));
        for json in [include_str!("../tauri.conf.json"), include_str!("../../package.json")] {
            assert!(json.contains(&format!("\"version\": \"{version}\"")));
        }
    }

    #[test]
    fn copying_a_file_onto_itself_keeps_it() {
        let file = temp_path("same.AppImage");
        let link = temp_path("same-link.AppImage");
        let _ = fs::remove_file(&link);
        fs::write(&file, "content").unwrap();
        std::os::unix::fs::symlink(&file, &link).unwrap();
        copy_unless_same(&file, &file).unwrap();
        copy_unless_same(&link, &file).unwrap();
        assert_eq!(fs::read_to_string(&file).unwrap(), "content");
        let other = temp_path("other.AppImage");
        copy_unless_same(&file, &other).unwrap();
        assert_eq!(fs::read_to_string(&other).unwrap(), "content");
        for f in [file, link, other] {
            fs::remove_file(f).unwrap();
        }
    }

    #[test]
    fn extracted_links_bring_their_targets() {
        use std::os::unix::fs::symlink;
        let root = temp_path("appimage-links");
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).unwrap();
        // As linuxdeploy builds them: only links at the root, .DirIcon through two
        symlink("usr/share/applications/app.desktop", root.join("app.desktop")).unwrap();
        symlink("app.png", root.join(".DirIcon")).unwrap();
        symlink("../secret.desktop", root.join("evil.desktop")).unwrap();
        symlink("/etc/os-release", root.join("absolute.desktop")).unwrap();
        let asked = std::cell::RefCell::new(Vec::new());
        follow_extracted_links(&root, |target| {
            asked.borrow_mut().push(target.to_string());
            let path = root.join(target);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            if target == "app.png" {
                symlink("usr/share/icons/app.png", &path).unwrap();
            } else {
                fs::write(&path, "[Desktop Entry]\nName=App\n").unwrap();
            }
            true
        });
        let mut asked = asked.into_inner();
        asked.sort();
        assert_eq!(asked, ["app.png", "usr/share/applications/app.desktop", "usr/share/icons/app.png"]);
        assert_eq!(embedded_desktop(&root).unwrap(), "[Desktop Entry]\nName=App\n");
        assert!(find_appimage_icon(&root, None).unwrap().ends_with("usr/share/icons/app.png"));
        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn appimage_icon_follows_names_and_symlinks() {
        let root = temp_path("appimage-icon");
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).unwrap();
        let real_root = fs::canonicalize(&root).unwrap();
        // .DirIcon -> app.svg (symlink inside the image), Icon=app.
        fs::write(root.join("app.svg"), "<svg/>").unwrap();
        std::os::unix::fs::symlink("app.svg", root.join(".DirIcon")).unwrap();
        assert_eq!(find_appimage_icon(&root, Some("app")), Some(real_root.join("app.svg")));
        assert_eq!(find_appimage_icon(&root, None), Some(real_root.join("app.svg")));
        assert_eq!(icon_extension(&root.join(".DirIcon")), "svg");

        // A named icon that is a symlink leaving the image is refused.
        let secret = temp_path("appimage-secret");
        fs::write(&secret, "secret").unwrap();
        std::os::unix::fs::symlink(&secret, root.join("evil.png")).unwrap();
        // evil.png is skipped; the lookup falls back to the safe .DirIcon.
        assert_eq!(find_appimage_icon(&root, Some("evil")), Some(real_root.join("app.svg")));

        // Dangling or escaping symlinks are refused.
        fs::remove_file(root.join("app.svg")).unwrap();
        assert_eq!(find_appimage_icon(&root, None), None);
        fs::remove_file(root.join(".DirIcon")).unwrap();
        std::os::unix::fs::symlink("/etc/passwd", root.join(".DirIcon")).unwrap();
        assert_eq!(find_appimage_icon(&root, None), None);
        // Relative escape through "..".
        fs::remove_file(root.join(".DirIcon")).unwrap();
        let rel = format!("../{}", secret.file_name().unwrap().to_string_lossy());
        std::os::unix::fs::symlink(&rel, root.join(".DirIcon")).unwrap();
        assert_eq!(find_appimage_icon(&root, None), None);
        let _ = fs::remove_file(&secret);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn parse_percent_reads_tool_output() {
        assert_eq!(parse_percent("(1/1) installation de foo  [######] 100%"), Some(100));
        assert_eq!(parse_percent("Installing 2/3… ████  42%"), Some(42));
        assert_eq!(parse_percent("Téléchargement 7,6%"), Some(8));
        assert_eq!(parse_percent(" 12% done, then 57%"), Some(57));
        assert_eq!(parse_percent("no number here %"), None);
        assert_eq!(parse_percent("ratio 250%"), None);
        assert_eq!(parse_percent("plain log line"), None);
    }

    #[test]
    fn parse_checksum_formats() {
        assert_eq!(parse_checksum_file(&format!("{}\n", H), "a.AppImage").as_deref(), Some(H));
        assert_eq!(parse_checksum_file(&format!("{}  a.AppImage", H), "a.AppImage").as_deref(), Some(H));
        assert_eq!(parse_checksum_file(&format!("{} *a.AppImage", H), "a.AppImage").as_deref(), Some(H));
        let multi = format!("{}  other.AppImage\n{}  a.AppImage\n", "0".repeat(64), H);
        assert_eq!(parse_checksum_file(&multi, "a.AppImage").as_deref(), Some(H));
        assert!(parse_checksum_file(&format!("{}  other.AppImage", H), "a.AppImage").is_none());
        assert!(parse_checksum_file("pas-un-hash", "a.AppImage").is_none());
        assert!(parse_checksum_file("", "a.AppImage").is_none());
    }
}
