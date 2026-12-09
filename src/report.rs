//! "Report a problem": a bug report with the technical details filled in.
//!
//! Wortfluss opens the GitHub bug form (.github/ISSUE_TEMPLATE/bug_report.yml) with its
//! fields prefilled through the address; the user reads it in the browser and submits it
//! themselves. Nothing is sent in the background and the program holds no GitHub token
//! (the repository is public: a token in the binary could be taken out and misused).
//! Without a GitHub account the same report can be saved as a text file and e-mailed.
//!
//! Privacy: never dictated text, clipboard, transcripts or API keys. Errors and log lines
//! are cleaned first: anything that looks like a key is removed, the home folder becomes
//! `~` and the user name `<user>`.
//!
//!   vtt report           open the prefilled form in the browser (and print the report)
//!   vtt report --print   only print the report
//!   vtt report --save    save it as a text file and open that

use crate::{config, platform};
use anyhow::Result;
use std::path::PathBuf;

const NEW_ISSUE: &str = "https://github.com/1a-khan/wortfluss/issues/new";
/// Errors kept for the report (newest last).
const KEEP_ERRORS: usize = 10;
/// Log lines looked at; fewer are sent when the address would get too long.
const LOG_LINES: usize = 40;
/// A log older than this is from another run: left out.
const LOG_MAX_AGE_DAYS: u64 = 3;
/// Browsers and GitHub accept about 8 KB in an address. Windows passes the address on
/// through the shell, which is safest well below that.
const MAX_URL: usize = if cfg!(windows) { 2000 } else { 7000 };

/// The file with the last errors (state folder): one line each, "YYYY-MM-DD HH:MM  text".
fn errors_file() -> Result<PathBuf> {
    Ok(platform::state_dir()?.join("errors.log"))
}

/// Remember an error the user was shown, for a later report. Cleaned before it is
/// written; failures to write are ignored (reporting must never cause errors itself).
pub fn record_error(msg: &str) {
    let Ok(path) = errors_file() else { return };
    let (y, mo, d, h, mi, _) = platform::local_time();
    // One line per error: a message over several lines is joined.
    let text = clean(&msg.split_whitespace().collect::<Vec<_>>().join(" "));
    let mut lines: Vec<String> = std::fs::read_to_string(&path)
        .map(|s| s.lines().map(String::from).collect())
        .unwrap_or_default();
    lines.push(format!("{y:04}-{mo:02}-{d:02} {h:02}:{mi:02}  {}", cut(&text, 400)));
    let skip = lines.len().saturating_sub(KEEP_ERRORS);
    if let Some(dir) = path.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    let _ = std::fs::write(&path, lines[skip..].join("\n") + "\n");
}

fn recent_errors() -> Vec<String> {
    errors_file()
        .and_then(|p| Ok(std::fs::read_to_string(p)?))
        // Cleaned again: the file may come from an older version or been edited.
        .map(|s| s.lines().filter(|l| !l.trim().is_empty()).map(|l| cut(&clean(l), 400)).collect())
        .unwrap_or_default()
}

/// The last lines of the background log, if it is from the last few days.
fn recent_log() -> Vec<String> {
    let Ok(path) = platform::log_file() else { return Vec::new() };
    let fresh = std::fs::metadata(&path)
        .and_then(|m| m.modified())
        .ok()
        .and_then(|t| t.elapsed().ok())
        .is_some_and(|age| age.as_secs() < LOG_MAX_AGE_DAYS * 86_400);
    if !fresh {
        return Vec::new();
    }
    let text = std::fs::read(&path).map(|b| String::from_utf8_lossy(&b).into_owned()).unwrap_or_default();
    let lines: Vec<&str> = text.lines().filter(|l| !l.trim().is_empty()).collect();
    lines[lines.len().saturating_sub(LOG_LINES)..]
        .iter()
        .map(|l| cut(&clean(&hide_mic_names(l)), 300))
        .collect()
}

/// Device names often carry the owner's name ("Jabra Anna"): "mic: …" up to the next
/// " · " and "Microphone: …" to the end of the line become "<microphone>".
fn hide_mic_names(line: &str) -> String {
    let mut s = line.to_string();
    for label in ["mic: ", "Microphone: ", "microphone: "] {
        if let Some(i) = s.find(label) {
            let start = i + label.len();
            let end = s[start..].find(" · ").map_or(s.len(), |e| start + e);
            s.replace_range(start..end, "<microphone>");
        }
    }
    s
}

pub struct Report {
    version: String,
    /// The bug form's "System" choice ("Linux (GNOME)", "Windows 11", ...).
    os_choice: String,
    /// More exact, e.g. "Ubuntu 26.04 LTS, GNOME, wayland".
    os_detail: String,
    /// The bug form's "Speech service" choice.
    service_choice: String,
    /// Speech and text model.
    models: String,
    /// The error this report is about (e.g. shown in the rewrite window), if any.
    error: Option<String>,
    errors: Vec<String>,
    log: Vec<String>,
}

/// Gather what is known. `error`: the error the user wants to report, if one.
pub fn collect(error: Option<&str>) -> Report {
    let cfg = config::load().unwrap_or_default();
    let provider = crate::providers::get(&cfg.provider);
    let set = cfg.settings(provider.id);
    let pick = |chosen: &str, default: Option<&str>| {
        let c = chosen.trim();
        if c.is_empty() { default.unwrap_or("default").to_string() } else { c.to_string() }
    };
    let speech = pick(&set.model, provider.models.first().map(|m| m.id));
    let text = pick(&set.correction_model, crate::providers::chat_models(provider.id).first().map(|m| m.id));
    let service_choice = match provider.id {
        "groq" => "Groq",
        "openrouter" => "OpenRouter",
        "openai" => "OpenAI",
        "mistral" => "Mistral",
        _ => "Custom",
    };
    let (os_choice, os_detail) = platform::os_version();
    Report {
        version: env!("CARGO_PKG_VERSION").to_string(),
        os_choice,
        os_detail: clean(&os_detail),
        service_choice: service_choice.to_string(),
        models: format!("{} · speech {} · text {}", provider.name, clean(&speech), clean(&text)),
        error: error.map(|e| cut(&clean(e.trim()), 600)),
        errors: recent_errors(),
        log: recent_log(),
    }
}

impl Report {
    /// The error being reported, else the newest one remembered (without its time).
    fn last_error(&self) -> Option<String> {
        self.error.clone().or_else(|| {
            self.errors.last().map(|l| l.split_once("  ").map_or(l.as_str(), |x| x.1).to_string())
        })
    }

    /// The first box of the form: room for the user's words, then the error.
    fn what(&self) -> String {
        let mut s = String::from("(Please describe what you did and what you expected.)\n\n");
        let last = self.last_error();
        if let Some(e) = last {
            s += &format!("Error shown by Wortfluss:\n> {e}\n");
        }
        s
    }

    /// The log box, with at most `log_lines` lines of the log.
    fn details(&self, log_lines: usize) -> String {
        let mut s = format!(
            "Wortfluss {} · {} · {}\n{}\n",
            self.version, self.os_choice, self.os_detail, self.models
        );
        if !self.errors.is_empty() {
            s += "\nRecent errors:\n";
            for e in &self.errors {
                s += &format!("{e}\n");
            }
        }
        let log = &self.log[self.log.len().saturating_sub(log_lines)..];
        if !log.is_empty() {
            s += "\nLog (last lines):\n";
            for l in log {
                s += &format!("{l}\n");
            }
        }
        s
    }

    fn title(&self) -> String {
        let last = self.last_error();
        match last {
            Some(e) => format!("Problem: {}", cut(&e, 70)),
            None => String::new(),
        }
    }

    /// The whole report as text (to read, copy or e-mail).
    pub fn text(&self) -> String {
        format!(
            "Wortfluss problem report\n\n{}\nSystem: {}\nService: {}\n\n{}",
            self.what(),
            self.os_choice,
            self.service_choice,
            self.details(usize::MAX)
        )
    }

    /// The address of the prefilled GitHub bug form, short enough for a browser: log
    /// lines are left out, oldest first, until it fits.
    pub fn issue_url(&self) -> String {
        let mut lines = self.log.len();
        loop {
            let params = [
                ("template", "bug_report.yml".to_string()),
                ("title", self.title()),
                ("what", self.what()),
                ("version", self.version.clone()),
                ("os", self.os_choice.clone()),
                ("service", self.service_choice.clone()),
                ("log", self.details(lines)),
            ];
            let url = format!(
                "{NEW_ISSUE}?{}",
                params
                    .iter()
                    .filter(|(_, v)| !v.is_empty())
                    .map(|(k, v)| format!("{k}={}", encode(v)))
                    .collect::<Vec<_>>()
                    .join("&")
            );
            if url.len() <= MAX_URL || lines == 0 {
                // Still too long without the log (many long errors): cut hard, at a
                // character boundary of the encoded text ('%xx' kept whole).
                return if url.len() <= MAX_URL { url } else { cut_encoded(&url, MAX_URL) };
            }
            lines -= 1;
        }
    }
}

/// Open the prefilled bug form in the browser. `error`: the error being reported.
pub fn open(error: Option<&str>) -> Result<()> {
    let report = collect(error);
    platform::open_path(std::path::Path::new(&report.issue_url()))
}

/// Save the report as a text file and open it (for people without a GitHub account).
pub fn save(error: Option<&str>) -> Result<PathBuf> {
    let report = collect(error);
    let path = platform::state_dir()?.join("problem-report.txt");
    std::fs::create_dir_all(path.parent().unwrap())?;
    std::fs::write(&path, report.text())?;
    platform::open_path(&path)?;
    Ok(path)
}

/// `vtt report [--print | --save]`
pub fn cmd(args: &[String]) -> Result<()> {
    match args.first().map(String::as_str) {
        Some("--print" | "print") => print!("{}", collect(None).text()),
        Some("--save" | "save" | "--copy" | "copy") => {
            let path = save(None)?;
            println!("Saved: {}\nSend it to the developer, e.g. by e-mail.", path.display());
        }
        None => {
            let report = collect(None);
            print!("{}", report.text());
            println!("\nOpening the bug form on GitHub. Check it, add what you did, then press \"Create\".");
            println!("No GitHub account? `vtt report --save` writes this report to a file to e-mail.");
            platform::open_path(std::path::Path::new(&report.issue_url()))?;
        }
        Some(other) => anyhow::bail!("unknown option {other}: vtt report [--print | --save]"),
    }
    Ok(())
}

/// Remove secrets and personal names from a line of text.
pub fn clean(text: &str) -> String {
    let home = ["HOME", "USERPROFILE"].iter().find_map(|v| std::env::var(v).ok().filter(|h| h.len() > 3));
    let user = ["USER", "USERNAME"].iter().find_map(|v| std::env::var(v).ok().filter(|u| u.len() >= 3));
    clean_with(text, home.as_deref(), user.as_deref())
}

fn clean_with(text: &str, home: Option<&str>, user: Option<&str>) -> String {
    let mut s = hide_file_names(text);
    if let Some(h) = home {
        s = s.replace(h, "~");
        if cfg!(windows) || h.contains('\\') {
            s = s.replace(&h.replace('\\', "/"), "~");
        }
    }
    if let Some(u) = user {
        s = replace_word(&s, u, "<user>");
    }
    // Words that look like keys or tokens.
    let mut out = String::with_capacity(s.len());
    let mut word = String::new();
    let mut after_bearer = false;
    let flush = |word: &mut String, out: &mut String, after_bearer: &mut bool| {
        if !word.is_empty() {
            if *after_bearer || looks_secret(word) {
                out.push_str("[removed]");
            } else {
                out.push_str(word);
            }
            *after_bearer = word.eq_ignore_ascii_case("bearer");
            word.clear();
        }
    };
    for c in s.chars() {
        if c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.' | '+' | '=') {
            word.push(c);
        } else {
            flush(&mut word, &mut out, &mut after_bearer);
            if !c.is_whitespace() && c != ':' {
                after_bearer = false;
            }
            out.push(c);
        }
    }
    flush(&mut word, &mut out, &mut after_bearer);
    out
}

/// Transcripts and recordings are named after the session ("Call with Müller.md"):
/// keep the folder, hide the name.
fn hide_file_names(text: &str) -> String {
    const EXT: [&str; 6] = [".md", ".wav", ".ogg", ".flac", ".mp3", ".txt"];
    let mut s = text.to_string();
    for ext in EXT {
        let mut from = 0;
        while let Some(i) = s[from..].find(ext).map(|i| i + from) {
            let end = i + ext.len();
            // Only a real ending: "notes.md" but not "x.mdx".
            if s[end..].chars().next().is_some_and(|c| c.is_alphanumeric()) {
                from = end;
                continue;
            }
            match s[..i].rfind(['/', '\\']) {
                Some(slash) => {
                    let hidden = format!("<file>{ext}");
                    s.replace_range(slash + 1..end, &hidden);
                    from = slash + 1 + hidden.len();
                }
                None => from = end,
            }
        }
    }
    s
}

/// API keys have known beginnings, or are long mixes of letters and digits (model names
/// like "whisper-large-v3-turbo" are lower case words with dashes and stay).
fn looks_secret(w: &str) -> bool {
    let w = w.trim_end_matches(['.', '=']);
    const PREFIXES: [&str; 7] = ["sk-", "sk_", "gsk_", "xai-", "AIza", "ghp_", "github_pat_"];
    if PREFIXES.iter().any(|p| w.starts_with(p)) && w.len() >= 16 {
        return true;
    }
    if w.len() < 24 {
        return false;
    }
    let digits = w.chars().any(|c| c.is_ascii_digit());
    let lower = w.chars().any(|c| c.is_ascii_lowercase());
    let upper = w.chars().any(|c| c.is_ascii_uppercase());
    let plain = w.chars().all(|c| c.is_ascii_alphanumeric());
    (digits && lower && upper) || (plain && digits && w.len() >= 32)
}

/// Replace `word` where it stands alone (not inside a longer word).
fn replace_word(s: &str, word: &str, with: &str) -> String {
    let mut out = String::new();
    let mut rest = s;
    let is_word = |c: char| c.is_alphanumeric() || c == '_';
    while let Some(i) = rest.find(word) {
        let before = rest[..i].chars().last().is_some_and(is_word)
            || (i == 0 && out.chars().last().is_some_and(is_word));
        let after = rest[i + word.len()..].chars().next().is_some_and(is_word);
        out.push_str(&rest[..i]);
        out.push_str(if before || after { word } else { with });
        rest = &rest[i + word.len()..];
    }
    out.push_str(rest);
    out
}

fn cut(s: &str, max: usize) -> String {
    if s.chars().count() <= max {
        s.to_string()
    } else {
        format!("{}…", s.chars().take(max).collect::<String>())
    }
}

fn cut_encoded(url: &str, max: usize) -> String {
    let mut end = max.min(url.len());
    // Don't split "%xx".
    if let Some(p) = url[..end].rfind('%') {
        if end - p < 3 {
            end = p;
        }
    }
    url[..end].to_string()
}

/// Percent-encoding for an address (everything but letters, digits and -_.~).
fn encode(s: &str) -> String {
    let mut out = String::with_capacity(s.len() * 3);
    for b in s.bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~') {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Report {
        Report {
            version: "0.6.3".into(),
            os_choice: "Linux (GNOME)".into(),
            os_detail: "Ubuntu 26.04 LTS, wayland".into(),
            service_choice: "OpenAI".into(),
            models: "OpenAI · speech whisper-1 · text gpt-5-mini".into(),
            error: Some("rewrite failed: HTTP 400: Unsupported parameter".into()),
            errors: vec!["2026-12-09 10:12  rewrite failed: HTTP 400".into()],
            log: (0..40).map(|i| format!("log line {i} {}", "x".repeat(150))).collect(),
        }
    }

    #[test]
    fn removes_keys_home_and_user() {
        let line = "key sk-proj-AbC123dEf456GhI789jKl0 failed for /home/anna/.config/vtt (anna) Bearer abc.def gsk_1234567890abcdefXYZ";
        let c = clean_with(line, Some("/home/anna"), Some("anna"));
        assert!(!c.contains("sk-proj"), "{c}");
        assert!(!c.contains("gsk_"), "{c}");
        assert!(!c.contains("anna"), "{c}");
        assert!(!c.contains("abc.def"), "{c}");
        assert!(c.contains("~/.config/vtt"), "{c}");
        assert!(c.contains("(<user>)"), "{c}");
        assert!(c.contains("Bearer [removed]"), "{c}");
    }

    #[test]
    fn keeps_ordinary_words_and_models() {
        let line = "OpenRouter openai/whisper-large-v3-turbo · keyboard detached: No such device (os error 19) Annabelle";
        assert_eq!(clean_with(line, Some("/home/anna"), Some("anna")), line);
        // Long mixed-case tokens without digits (e.g. words joined in camel case) stay.
        assert!(!looks_secret("StatusNotifierWatcherService"));
        assert!(looks_secret("AbCdEf0123456789GhIjKlMnOp"));
        assert!(looks_secret("0123456789abcdef0123456789abcdef"));
    }

    #[test]
    fn hides_session_names() {
        let line = "Session saved (5 min): /home/anna/Documents/vtt/2026-11-19 09-47 Call with Müller.md";
        assert_eq!(
            clean_with(line, Some("/home/anna"), Some("anna")),
            "Session saved (5 min): ~/Documents/vtt/<file>.md"
        );
        let win = clean_with(r"kept audio: C:\Users\Anna\Documents\Wortfluss\Meeting X.wav, retry", Some(r"C:\Users\Anna"), None);
        assert_eq!(win, r"kept audio: ~\Documents\Wortfluss\<file>.wav, retry");
        assert_eq!(hide_file_names("see README.md and x.mdx"), "see README.md and x.mdx");
    }

    #[test]
    fn hides_microphone_names() {
        assert_eq!(
            hide_mic_names("vtt ready: OpenRouter x · mic: system default (now: Jabra Anna) · 2 keyboard(s)"),
            "vtt ready: OpenRouter x · mic: <microphone> · 2 keyboard(s)"
        );
        assert_eq!(hide_mic_names("Microphone: Anna's AirPods (now: x)"), "Microphone: <microphone>");
    }

    #[test]
    fn windows_paths() {
        let c = clean_with(r"C:\Users\Anna\AppData\Local\Wortfluss\vtt.log", Some(r"C:\Users\Anna"), Some("Anna"));
        assert_eq!(c, r"~\AppData\Local\Wortfluss\vtt.log");
    }

    #[test]
    fn url_has_the_form_fields_and_fits() {
        let r = sample();
        let url = r.issue_url();
        assert!(url.starts_with("https://github.com/1a-khan/wortfluss/issues/new?template=bug_report.yml&"));
        for field in ["&title=", "&what=", "&version=0.6.3", "&os=Linux%20%28GNOME%29", "&service=OpenAI", "&log="] {
            assert!(url.contains(field), "{field} missing in {url}");
        }
        assert!(url.len() <= MAX_URL);
        // The newest log lines are the ones kept.
        assert!(url.contains("log%20line%2039"));
        assert!(!url.contains("log%20line%200%20"));
    }

    #[test]
    fn text_has_everything() {
        let t = sample().text();
        assert!(t.contains("Error shown by Wortfluss:\n> rewrite failed: HTTP 400: Unsupported parameter"));
        assert!(t.contains("Recent errors:\n2026-12-09 10:12  rewrite failed"));
        assert!(t.contains("log line 0 ") && t.contains("log line 39 "));
    }

    #[test]
    fn encoding() {
        assert_eq!(encode("a b&c=ü"), "a%20b%26c%3D%C3%BC");
        assert_eq!(cut_encoded("abc%C3%BC", 5), "abc");
    }
}
