use tauri::State;

use core_persistence::HighlightRule;

use crate::error::AppError;
use crate::state::AppState;

pub(crate) fn rebuild_highlighter(state: &AppState) {
    let rules = state.db.list_highlight_rules().unwrap_or_default();
    let converted: Vec<core_highlight::HighlightRule> = rules
        .into_iter()
        .map(|r| core_highlight::HighlightRule {
            id: r.id,
            name: r.name,
            pattern: r.pattern,
            is_regex: r.is_regex,
            fg_color: r.fg_color,
            bg_color: r.bg_color,
            bold: r.bold,
            underline: r.underline,
            enabled: r.enabled,
            sort_order: r.sort_order,
        })
        .collect();
    if let Ok(mut h) = state.highlighter.write() {
        *h = core_highlight::Highlighter::new(converted);
    }
}

#[tauri::command]
pub async fn list_highlight_rules(
    state: State<'_, AppState>,
) -> Result<Vec<HighlightRule>, AppError> {
    state
        .db
        .list_highlight_rules()
        .map_err(|e| AppError::Internal(e.to_string()))
}

/// A pattern the highlighter can compile and no other rule already uses.
/// `own_id` is the rule being edited, which may keep its own pattern.
fn check_pattern(
    rules: &[HighlightRule],
    own_id: Option<i64>,
    pattern: &str,
    is_regex: bool,
) -> Result<(), String> {
    if pattern.trim().is_empty() {
        return Err("Pattern is required".into());
    }
    core_highlight::compile(pattern, is_regex).map_err(|e| {
        if is_regex {
            format!("Invalid regex: {e}")
        } else {
            format!("Invalid pattern: {e}")
        }
    })?;
    if let Some(other) = rules
        .iter()
        .find(|r| Some(r.id) != own_id && r.pattern == pattern && r.is_regex == is_regex)
    {
        return Err(format!(
            "The rule \u{201c}{}\u{201d} already has this pattern",
            other.name
        ));
    }
    Ok(())
}

#[tauri::command]
#[allow(clippy::too_many_arguments)]
pub async fn create_highlight_rule(
    state: State<'_, AppState>,
    name: String,
    pattern: String,
    is_regex: bool,
    fg_color: Option<String>,
    bg_color: Option<String>,
    bold: bool,
    underline: bool,
) -> Result<i64, AppError> {
    let rules = state
        .db
        .list_highlight_rules()
        .map_err(|e| AppError::Internal(e.to_string()))?;
    check_pattern(&rules, None, &pattern, is_regex).map_err(AppError::Internal)?;
    let id = state
        .db
        .create_highlight_rule(
            &name,
            &pattern,
            is_regex,
            fg_color.as_deref(),
            bg_color.as_deref(),
            bold,
            underline,
        )
        .map_err(|e| AppError::Internal(e.to_string()))?;
    rebuild_highlighter(&state);
    Ok(id)
}

/// Where a pattern matches in a sample line, in UTF-16 units, using the same
/// engine as the terminal. An invalid pattern is the error.
#[tauri::command]
pub async fn test_highlight_pattern(
    pattern: String,
    is_regex: bool,
    sample: String,
) -> Result<Vec<(usize, usize)>, AppError> {
    core_highlight::match_ranges(&pattern, is_regex, &sample).map_err(AppError::Internal)
}

#[tauri::command]
pub async fn toggle_highlight_rule(
    state: State<'_, AppState>,
    id: i64,
    enabled: bool,
) -> Result<(), AppError> {
    state
        .db
        .toggle_highlight_rule(id, enabled)
        .map_err(|e| AppError::Internal(e.to_string()))?;
    rebuild_highlighter(&state);
    Ok(())
}

#[tauri::command]
pub async fn delete_highlight_rule(state: State<'_, AppState>, id: i64) -> Result<(), AppError> {
    state
        .db
        .delete_highlight_rule(id)
        .map_err(|e| AppError::Internal(e.to_string()))?;
    rebuild_highlighter(&state);
    Ok(())
}

#[tauri::command]
#[allow(clippy::too_many_arguments)]
pub async fn update_highlight_rule(
    state: State<'_, AppState>,
    id: i64,
    name: String,
    pattern: String,
    is_regex: bool,
    fg_color: Option<String>,
    bg_color: Option<String>,
    bold: bool,
    underline: bool,
    enabled: bool,
) -> Result<(), AppError> {
    let name = name.trim();
    if name.is_empty() {
        return Err(AppError::Internal("Name is required".into()));
    }
    let rules = state
        .db
        .list_highlight_rules()
        .map_err(|e| AppError::Internal(e.to_string()))?;
    let current = rules
        .iter()
        .find(|r| r.id == id)
        .ok_or_else(|| AppError::Internal("This rule no longer exists".into()))?;
    // A rule whose pattern stays is not re-checked: an old rule that no
    // longer compiles can still be renamed or recoloured.
    let pattern_changed = current.pattern != pattern || current.is_regex != is_regex;
    if pattern_changed {
        check_pattern(&rules, Some(id), &pattern, is_regex).map_err(AppError::Internal)?;
        state
            .db
            .set_highlight_rule_pattern(id, &pattern, is_regex)
            .map_err(|e| AppError::Internal(e.to_string()))?;
    }
    state
        .db
        .update_highlight_rule(
            id,
            name,
            fg_color.as_deref(),
            bg_color.as_deref(),
            bold,
            underline,
            enabled,
        )
        .map_err(|e| AppError::Internal(e.to_string()))?;
    rebuild_highlighter(&state);
    Ok(())
}

// ---------------------------------------------------------------------------
// Export / import of the rules alone (the full environment export also
// carries them, together with sessions and snippets).
// ---------------------------------------------------------------------------

/// Marks a file as a ZapTerm highlight-rules export.
const RULES_FORMAT: &str = "zapx-highlight-rules";
const RULES_VERSION: u32 = 1;

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, PartialEq)]
pub struct RuleEntry {
    pub name: String,
    pub pattern: String,
    #[serde(default)]
    pub is_regex: bool,
    #[serde(default)]
    pub fg_color: Option<String>,
    #[serde(default)]
    pub bg_color: Option<String>,
    #[serde(default)]
    pub bold: bool,
    #[serde(default)]
    pub underline: bool,
    #[serde(default = "default_true")]
    pub enabled: bool,
}

fn default_true() -> bool {
    true
}

#[derive(Debug, serde::Serialize, serde::Deserialize)]
struct RulesFile {
    format: String,
    version: u32,
    rules: Vec<RuleEntry>,
}

#[derive(Debug, Default, serde::Serialize, PartialEq)]
pub struct RulesImportSummary {
    pub added: usize,
    /// Same pattern (and regex flag) as an existing rule.
    pub skipped: usize,
    /// Rules that were left out, with the reason.
    pub invalid: Vec<String>,
}

fn rules_to_json(rules: &[HighlightRule]) -> Result<String, serde_json::Error> {
    let file = RulesFile {
        format: RULES_FORMAT.into(),
        version: RULES_VERSION,
        rules: rules
            .iter()
            .map(|r| RuleEntry {
                name: r.name.clone(),
                pattern: r.pattern.clone(),
                is_regex: r.is_regex,
                fg_color: r.fg_color.clone(),
                bg_color: r.bg_color.clone(),
                bold: r.bold,
                underline: r.underline,
                enabled: r.enabled,
            })
            .collect(),
    };
    serde_json::to_string_pretty(&file)
}

fn valid_color(c: &Option<String>) -> bool {
    match c {
        None => true,
        Some(s) => {
            s.len() == 7 && s.starts_with('#') && s[1..].chars().all(|ch| ch.is_ascii_hexdigit())
        }
    }
}

/// Parse an export and keep the rules worth adding: valid, and not already
/// present (same pattern + regex flag, the rule's identity) in `existing` or
/// earlier in the file.
fn plan_import(
    json: &str,
    existing: &[HighlightRule],
) -> Result<(Vec<RuleEntry>, RulesImportSummary), String> {
    let file: RulesFile =
        serde_json::from_str(json).map_err(|e| format!("Not a highlight rules file: {e}"))?;
    if file.format != RULES_FORMAT {
        return Err(format!(
            "Not a highlight rules file (format \"{}\")",
            file.format
        ));
    }
    if file.version > RULES_VERSION {
        return Err(format!(
            "This file was made by a newer version (format version {})",
            file.version
        ));
    }
    let mut seen: std::collections::HashSet<(String, bool)> = existing
        .iter()
        .map(|r| (r.pattern.clone(), r.is_regex))
        .collect();
    let mut summary = RulesImportSummary::default();
    let mut keep = Vec::new();
    for mut r in file.rules {
        r.name = r.name.trim().to_string();
        let label = if r.name.is_empty() {
            r.pattern.clone()
        } else {
            r.name.clone()
        };
        if r.name.is_empty() || r.pattern.trim().is_empty() {
            summary
                .invalid
                .push(format!("{label}: name and pattern are required"));
            continue;
        }
        if r.is_regex {
            if let Err(e) = regex::Regex::new(&r.pattern) {
                summary
                    .invalid
                    .push(format!("{label}: invalid regex ({e})"));
                continue;
            }
        }
        if !valid_color(&r.fg_color) || !valid_color(&r.bg_color) {
            summary
                .invalid
                .push(format!("{label}: colors must look like #rrggbb"));
            continue;
        }
        if !seen.insert((r.pattern.clone(), r.is_regex)) {
            summary.skipped += 1;
            continue;
        }
        keep.push(r);
    }
    Ok((keep, summary))
}

#[tauri::command]
pub async fn export_highlight_rules(
    state: State<'_, AppState>,
    path: String,
) -> Result<usize, AppError> {
    let rules = state
        .db
        .list_highlight_rules()
        .map_err(|e| AppError::Internal(e.to_string()))?;
    let json = rules_to_json(&rules).map_err(|e| AppError::Internal(e.to_string()))?;
    std::fs::write(&path, json).map_err(|e| AppError::Internal(format!("{path}: {e}")))?;
    Ok(rules.len())
}

#[tauri::command]
pub async fn import_highlight_rules(
    state: State<'_, AppState>,
    path: String,
) -> Result<RulesImportSummary, AppError> {
    let json =
        std::fs::read_to_string(&path).map_err(|e| AppError::Internal(format!("{path}: {e}")))?;
    let existing = state
        .db
        .list_highlight_rules()
        .map_err(|e| AppError::Internal(e.to_string()))?;
    let (rules, mut summary) = plan_import(&json, &existing).map_err(AppError::Internal)?;
    for r in rules {
        let id = state
            .db
            .create_highlight_rule(
                &r.name,
                &r.pattern,
                r.is_regex,
                r.fg_color.as_deref(),
                r.bg_color.as_deref(),
                r.bold,
                r.underline,
            )
            .map_err(|e| AppError::Internal(e.to_string()))?;
        if !r.enabled {
            state
                .db
                .toggle_highlight_rule(id, false)
                .map_err(|e| AppError::Internal(e.to_string()))?;
        }
        summary.added += 1;
    }
    rebuild_highlighter(&state);
    Ok(summary)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rule(id: i64, name: &str, pattern: &str, is_regex: bool) -> HighlightRule {
        HighlightRule {
            id,
            name: name.into(),
            pattern: pattern.into(),
            is_regex,
            fg_color: Some("#ff0000".into()),
            bg_color: None,
            bold: true,
            underline: false,
            enabled: true,
            sort_order: id as i32,
        }
    }

    #[test]
    fn check_pattern_validates_and_rejects_duplicates() {
        let rules = vec![
            rule(1, "Err", "ERROR", false),
            rule(2, "Down", r"\bdown\b", true),
        ];
        // New, valid.
        assert!(check_pattern(&rules, None, "(?i)disable", true).is_ok());
        // Invalid regex — but fine as plain text.
        let e = check_pattern(&rules, None, "(unclosed", true).unwrap_err();
        assert!(e.starts_with("Invalid regex"), "{e}");
        assert!(check_pattern(&rules, None, "(unclosed", false).is_ok());
        assert!(check_pattern(&rules, None, "  ", false).is_err());
        // Another rule has it; the rule itself may keep it.
        let e = check_pattern(&rules, Some(2), "ERROR", false).unwrap_err();
        assert!(e.contains("Err"), "{e}");
        assert!(check_pattern(&rules, Some(1), "ERROR", false).is_ok());
        // Same text, other kind, is a different rule.
        assert!(check_pattern(&rules, None, "ERROR", true).is_ok());
    }

    #[test]
    fn export_round_trips_into_import() {
        let rules = vec![
            rule(1, "Err", "%ERROR", false),
            rule(2, "Down", r"\bdown\b", true),
        ];
        let json = rules_to_json(&rules).unwrap();
        assert!(json.contains("\"format\": \"zapx-highlight-rules\""));
        let (keep, summary) = plan_import(&json, &[]).unwrap();
        assert_eq!(keep.len(), 2);
        assert_eq!(keep[1].pattern, r"\bdown\b");
        assert!(keep[0].bold && keep[0].enabled);
        assert_eq!(summary, RulesImportSummary::default());
    }

    #[test]
    fn import_skips_rules_already_present() {
        let json = rules_to_json(&[rule(1, "Err", "%ERROR", false)]).unwrap();
        let existing = vec![rule(9, "Other name", "%ERROR", false)];
        let (keep, summary) = plan_import(&json, &existing).unwrap();
        assert!(keep.is_empty());
        assert_eq!(summary.skipped, 1);
        // Same text as a regex is a different rule.
        let existing = vec![rule(9, "Rx", "%ERROR", true)];
        assert_eq!(plan_import(&json, &existing).unwrap().0.len(), 1);
    }

    #[test]
    fn import_drops_duplicates_inside_the_file() {
        let json = rules_to_json(&[rule(1, "A", "x", false), rule(2, "B", "x", false)]).unwrap();
        let (keep, summary) = plan_import(&json, &[]).unwrap();
        assert_eq!(keep.len(), 1);
        assert_eq!(summary.skipped, 1);
    }

    #[test]
    fn import_reports_invalid_rules() {
        let json = r#"{"format":"zapx-highlight-rules","version":1,"rules":[
            {"name":"Bad rx","pattern":"(unclosed","is_regex":true},
            {"name":"","pattern":"x"},
            {"name":"Bad color","pattern":"y","fg_color":"red"},
            {"name":"Ok","pattern":"z"}
        ]}"#;
        let (keep, summary) = plan_import(json, &[]).unwrap();
        assert_eq!(keep.len(), 1);
        assert_eq!(keep[0].name, "Ok");
        assert!(keep[0].enabled, "enabled defaults to true");
        assert_eq!(summary.invalid.len(), 3);
        assert!(summary.invalid[0].starts_with("Bad rx: invalid regex"));
    }

    #[test]
    fn import_rejects_other_files() {
        assert!(plan_import(r#"{"sessions":[]}"#, &[]).is_err());
        assert!(plan_import(r#"{"format":"other","version":1,"rules":[]}"#, &[]).is_err());
        assert!(plan_import(
            r#"{"format":"zapx-highlight-rules","version":99,"rules":[]}"#,
            &[]
        )
        .is_err());
    }
    /// The built-in rules a fresh database gets, applied to real command
    /// output: returns (matched text, rule name) in order for one line.
    fn colored(rules: &[HighlightRule], line: &str) -> Vec<(String, String)> {
        // Give every rule a unique colour so the output tells which matched.
        let tagged: Vec<core_highlight::HighlightRule> = rules
            .iter()
            .enumerate()
            .map(|(i, r)| core_highlight::HighlightRule {
                id: r.id,
                name: r.name.clone(),
                pattern: r.pattern.clone(),
                is_regex: r.is_regex,
                fg_color: Some(format!("#0000{:02x}", i)),
                bg_color: None,
                bold: false,
                underline: false,
                enabled: r.enabled,
                sort_order: r.sort_order,
            })
            .collect();
        let out =
            String::from_utf8(core_highlight::Highlighter::new(tagged).apply(line.as_bytes()))
                .unwrap();
        let mut found = vec![];
        let mut rest = out.as_str();
        while let Some(i) = rest.find("\x1b[38;2;0;0;") {
            let after = &rest[i + "\x1b[38;2;0;0;".len()..];
            let m = after.find('m').unwrap();
            let idx: usize = after[..m].parse().unwrap();
            let body = &after[m + 1..];
            let end = body.find("\x1b[0m").unwrap();
            found.push((body[..end].to_string(), rules[idx].name.clone()));
            rest = &body[end..];
        }
        found
    }

    fn default_rules() -> Vec<HighlightRule> {
        static N: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        let n = N.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!(
            "zapterm-highlight-defaults-{}-{n}.db",
            std::process::id()
        ));
        let _ = std::fs::remove_file(&path);
        let db = core_persistence::Database::open(&path).expect("open temp db");
        let rules = db.list_highlight_rules().unwrap();
        let _ = std::fs::remove_file(&path);
        rules
    }

    fn texts(found: &[(String, String)], rule: &str) -> Vec<String> {
        found
            .iter()
            .filter(|(_, r)| r == rule)
            .map(|(t, _)| t.trim().to_string())
            .collect()
    }

    #[test]
    fn default_rules_all_compile_and_are_unique() {
        let rules = default_rules();
        assert_eq!(rules.len(), 24);
        for r in &rules {
            regex::Regex::new(&r.pattern).unwrap_or_else(|e| panic!("{}: {e}", r.name));
        }
        let mut patterns: Vec<&str> = rules.iter().map(|r| r.pattern.as_str()).collect();
        patterns.sort();
        patterns.dedup();
        assert_eq!(patterns.len(), rules.len());
    }

    #[test]
    fn default_rules_on_macos_df() {
        let rules = default_rules();
        let f = colored(
            &rules,
            "/dev/disk3s5     460Gi   318Gi   108Gi    75%    2.1M  1.1G    0%   /System/Volumes/Data\r\n",
        );
        assert_eq!(
            texts(&f, "Unix path"),
            ["/dev/disk3s5", "/System/Volumes/Data"]
        );
        assert_eq!(
            texts(&f, "Size"),
            ["460Gi", "318Gi", "108Gi", "2.1M", "1.1G"]
        );
        assert_eq!(texts(&f, "Usage 70–89%"), ["75%"]);
        assert_eq!(texts(&f, "Usage <70%"), ["0%"]);

        let f = colored(
            &rules,
            "devfs            206Ki   206Ki     0Bi   100%     716     0  100%   /dev\n",
        );
        assert_eq!(texts(&f, "Usage ≥98%"), ["100%", "100%"]);
        assert_eq!(texts(&f, "Size"), ["206Ki", "206Ki", "0Bi"]);
        assert_eq!(texts(&f, "Unix path"), ["/dev"]);

        let f = colored(&rules, "/dev/disk1s2     500Mi   6.0Mi   481Mi     2%       1  4.9M    0%   /System/Volumes/xarts\n");
        assert_eq!(texts(&f, "Usage <70%"), ["2%", "0%"]);
        let f = colored(&rules, "/dev/disk3s2     460Gi    15Gi   108Gi    13%    1.7k  1.1G    0%   /System/Volumes/Preboot\n");
        assert_eq!(
            texts(&f, "Size"),
            ["460Gi", "15Gi", "108Gi", "1.7k", "1.1G"]
        );
        let f = colored(&rules, "/dev/sda1   50G   46G  2.5G  95% /\n");
        assert_eq!(texts(&f, "Usage 90–97%"), ["95%"]);
    }

    /// FortiOS `get system status` reports settings as enable / disable.
    #[test]
    fn default_rules_colour_enable_and_disable() {
        let rules = default_rules();
        let f = colored(&rules, "Private Encryption: Disable\r\n");
        assert_eq!(texts(&f, "Status: warning"), ["Disable"]);
        let f = colored(&rules, "Virtual domain configuration: disable\r\n");
        assert_eq!(texts(&f, "Status: warning"), ["disable"]);
        let f = colored(&rules, "FIPS-CC mode: disable\r\n");
        assert_eq!(texts(&f, "Status: warning"), ["disable"]);
        let f = colored(&rules, "set status enable\r\n    set allowaccess ping\r\n");
        assert_eq!(texts(&f, "Status: good"), ["enable"]);
        let f = colored(&rules, "Log hard disk: Enable\r\n");
        assert_eq!(texts(&f, "Status: good"), ["Enable"]);
        // The longer forms still count, and longer words are left alone.
        let f = colored(&rules, "port1 is enabled, port2 is disabled\n");
        assert_eq!(texts(&f, "Status: good"), ["enabled"]);
        assert_eq!(texts(&f, "Status: warning"), ["disabled"]);
        let f = colored(&rules, "enablement disables\n");
        assert!(texts(&f, "Status: good").is_empty());
        assert!(texts(&f, "Status: warning").is_empty());
    }

    /// Log levels in capitals, interface states in any case, IPv4 prefixes,
    /// whole ISO timestamps and muted zero counters (migration 030).
    #[test]
    fn default_rules_on_logs_and_counters() {
        let rules = default_rules();
        let f = colored(
            &rules,
            "2026-12-20T08:10:13.789Z ERROR failed to connect: connection refused\n",
        );
        assert_eq!(
            texts(&f, "Timestamp (ISO 8601)"),
            ["2026-12-20T08:10:13.789Z"]
        );
        assert!(texts(&f, "Time").is_empty(), "no stray piece of the time");
        assert_eq!(texts(&f, "Error keyword"), ["ERROR"]);
        let f = colored(
            &rules,
            "2026-12-20 08:10:12+01:00 WARN config key is deprecated\n",
        );
        assert_eq!(
            texts(&f, "Timestamp (ISO 8601)"),
            ["2026-12-20 08:10:12+01:00"]
        );
        assert_eq!(texts(&f, "Warning keyword"), ["WARN"]);
        // A date alone is still a date.
        let f = colored(&rules, "released on 2026-11-14\n");
        assert_eq!(texts(&f, "Date"), ["2026-11-14"]);

        let f = colored(
            &rules,
            "2: eth0: <BROADCAST,MULTICAST,UP,LOWER_UP> mtu 1500 state UP\n",
        );
        assert_eq!(texts(&f, "Interface up"), ["UP", "UP"]);
        let f = colored(
            &rules,
            "3: eth1: <BROADCAST,MULTICAST> mtu 1500 state DOWN\n",
        );
        assert_eq!(texts(&f, "Interface down"), ["DOWN"]);
        let f = colored(&rules, "3f2a1b9c8d7e   nginx:1.27    Up 2 hours   web\n");
        assert_eq!(texts(&f, "Interface up"), ["Up"]);
        // Longer words are left alone.
        let f = colored(&rules, "backup update setup DOWNLOAD\n");
        assert!(texts(&f, "Interface up").is_empty());
        assert!(texts(&f, "Interface down").is_empty());

        let f = colored(
            &rules,
            "    inet 192.168.1.20/24 brd 192.168.1.255 scope global\n",
        );
        assert_eq!(
            texts(&f, "IPv4 address"),
            ["192.168.1.20/24", "192.168.1.255"]
        );

        let f = colored(
            &rules,
            "     0 input errors, 0 CRC, 0 frame\n     0 output errors, 0 collisions, 1 interface resets\n",
        );
        assert_eq!(
            texts(&f, "Zero counter"),
            ["0 input errors", "0 output errors", "0 collisions"]
        );
        assert!(texts(&f, "Status: bad").is_empty());
        let f = colored(
            &rules,
            "        RX errors 0  dropped 3  overruns 0  frame 0\n",
        );
        assert_eq!(texts(&f, "Zero counter"), ["errors 0"]);
        assert_eq!(texts(&f, "Status: bad"), ["dropped"]);
        // A count that is not zero stays red.
        let f = colored(&rules, "     12 input errors, 10 drops\n");
        assert_eq!(texts(&f, "Status: bad"), ["errors", "drops"]);
        assert!(texts(&f, "Zero counter").is_empty());
    }

    #[test]
    fn default_rules_on_network_output() {
        let rules = default_rules();
        // Times are no longer taken for IPv6 addresses.
        let f = colored(&rules, "System time: Fri Nov 13 12:05:11 2026\r\n");
        assert_eq!(texts(&f, "Time"), ["12:05:11"]);
        assert_eq!(texts(&f, "Date"), ["Nov 13"]);
        assert!(texts(&f, "IPv6 address").is_empty());

        let f = colored(
            &rules,
            "inet6 fe80::1c2b:3aff:fe4d:5e6f%en0 prefixlen 64 2001:db8::1/64\n",
        );
        assert_eq!(
            texts(&f, "IPv6 address"),
            ["fe80::1c2b:3aff:fe4d:5e6f", "2001:db8::1/64"]
        );

        let f = colored(
            &rules,
            "  ether 00:1a:2b:3c:4d:5e  Internet  10.0.0.1  0050.56c0.0001\n",
        );
        assert_eq!(texts(&f, "MAC (colon)"), ["00:1a:2b:3c:4d:5e"]);
        assert_eq!(texts(&f, "IPv4 address"), ["10.0.0.1"]);
        assert_eq!(texts(&f, "MAC (Cisco dotted)"), ["0050.56c0.0001"]);

        let f = colored(
            &rules,
            "GigabitEthernet0/1 is up, line protocol is down, Full-duplex, 1000Mb/s\n",
        );
        assert_eq!(texts(&f, "Interface up"), ["up"]);
        assert_eq!(texts(&f, "Interface down"), ["down"]);
        assert_eq!(texts(&f, "Status: good"), ["Full"]);
        assert_eq!(texts(&f, "Size"), ["1000Mb/s"]);
        assert!(
            texts(&f, "Unix path").is_empty(),
            "interface names are not paths"
        );

        let f = colored(
            &rules,
            "4 packets transmitted, 4 packets received, 0.0% packet loss\n",
        );
        assert_eq!(texts(&f, "Usage <70%"), ["0.0%"]);

        let f = colored(
            &rules,
            "Request timeout for icmp_seq 3; Destination Host Unreachable\n",
        );
        assert_eq!(texts(&f, "Status: bad"), ["timeout", "Unreachable"]);

        let f = colored(
            &rules,
            "BGP neighbor 192.0.2.1 Established, 10 errors, 3 drops\n",
        );
        assert_eq!(texts(&f, "Status: good"), ["Established"]);
        assert_eq!(texts(&f, "Status: bad"), ["errors", "drops"]);

        let f = colored(
            &rules,
            "curl -I https://example.com/path?x=1 saved 1.2 MB in 2026-11-14\n",
        );
        assert_eq!(texts(&f, "URL"), ["https://example.com/path?x=1"]);
        assert_eq!(texts(&f, "Size"), ["1.2 MB"]);
        assert_eq!(texts(&f, "Date"), ["2026-11-14"]);

        // No colour where there is nothing to say.
        assert!(colored(&rules, "fw-hq-01 # get system status\n").is_empty());
        assert!(colored(&rules, "Filesystem  Size  Used Avail Use% Mounted on\n").is_empty());
    }
}
