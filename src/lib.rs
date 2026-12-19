use std::{collections::BTreeSet, process::{Command, Stdio}};

pub const SNAPPER: &str = "/usr/bin/snapper";
pub const HELPER: &str = "/usr/libexec/snappergui-helper";
pub const CONFIG_COLS: &str = "config,subvolume";
pub const SNAP_COLS: &str = "number,type,pre-number,date,user,cleanup,description,active,default,used-space,userdata";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Config { pub name: String, pub subvolume: String }

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Snapshot {
    pub id: u32, pub kind: String, pub pre: Option<u32>, pub date: String, pub user: String,
    pub cleanup: String, pub description: String, pub active: String, pub default: String,
    pub used: String, pub userdata: String,
}
impl Snapshot {
    pub fn protection(&self) -> Option<&'static str> {
        if self.id == 0 { Some("Current filesystem") }
        else if self.active == "yes" { Some("Active snapshot") }
        else if self.default == "yes" { Some("Default snapshot") }
        else if self.active != "no" || self.default != "no" { Some("Protection status unknown") }
        else if self.userdata.split(',').any(|v| v.trim() == "important=yes") { Some("Important snapshot") }
        else { None }
    }
    pub fn size_display(&self) -> String {
        match self.used.parse::<u64>() {
            Ok(n) if n >= 1_073_741_824 => format!("{:.1} GiB", n as f64 / 1_073_741_824.0),
            Ok(n) if n >= 1_048_576 => format!("{:.1} MiB", n as f64 / 1_048_576.0),
            Ok(n) if n >= 1024 => format!("{:.1} KiB", n as f64 / 1024.0),
            Ok(n) => format!("{n} B"),
            Err(_) => "—".to_owned(),
        }
    }
}

fn records(input: &str, width: usize) -> Result<Vec<csv::StringRecord>, String> {
    let mut reader = csv::ReaderBuilder::new().has_headers(false).from_reader(input.as_bytes());
    let mut rows = Vec::new();
    for row in reader.records() {
        let row = row.map_err(|e| format!("Invalid Snapper CSV: {e}"))?;
        if row.len() != width { return Err(format!("Unexpected CSV column count (expected {width}, got {})", row.len())); }
        rows.push(row);
    }
    Ok(rows)
}
pub fn parse_configs(input: &str) -> Result<Vec<Config>, String> {
    let mut names = BTreeSet::new();
    records(input, 2)?.into_iter().map(|r| {
        if !valid_config(&r[0]) || !names.insert(r[0].to_owned()) { return Err("Invalid or duplicate configuration name".into()); }
        Ok(Config { name: r[0].into(), subvolume: r[1].into() })
    }).collect()
}
pub fn parse_snapshots(input: &str) -> Result<Vec<Snapshot>, String> {
    let mut ids = BTreeSet::new();
    let mut rows: Vec<Snapshot> = records(input, 11)?.into_iter().map(|r| {
        let id = r[0].parse::<u32>().map_err(|_| "Invalid snapshot ID".to_owned())?;
        if !ids.insert(id) { return Err("Duplicate snapshot number".into()); }
        let pre = if r[2].is_empty() { None } else { Some(r[2].parse::<u32>().map_err(|_| "Invalid pre-snapshot number".to_owned())?) };
        Ok(Snapshot { id, kind: r[1].into(), pre, date: r[3].into(), user: r[4].into(),
            cleanup: r[5].into(), description: r[6].into(), active: r[7].into(), default: r[8].into(), used: r[9].into(), userdata: r[10].into() })
    }).collect::<Result<_, String>>()?;
    rows.sort_by_key(|r| std::cmp::Reverse(r.id));
    Ok(rows)
}
pub fn valid_config(s: &str) -> bool {
    !s.is_empty() && !s.starts_with('-') && s.len() <= 255 && !s.chars().any(char::is_control)
}
pub fn valid_description(s: &str) -> bool {
    !s.trim().is_empty() && s.len() <= 1024 && !s.chars().any(char::is_control)
}
pub fn check_delete(rows: &[Snapshot], ids: &[u32]) -> Result<(), String> {
    if ids.is_empty() || ids.len() > 100 { return Err("Select between 1 and 100 snapshots.".into()); }
    let set: BTreeSet<_> = ids.iter().copied().collect();
    if set.len() != ids.len() { return Err("Duplicate snapshot IDs.".into()); }
    for id in ids {
        let row = rows.iter().find(|r| r.id == *id).ok_or_else(|| format!("Snapshot {id} no longer exists."))?;
        if let Some(reason) = row.protection() { return Err(format!("Cannot delete snapshot {id}: {reason}.")); }
    }
    // Never break a pre/post pair through this frontend.
    for row in rows {
        if let Some(pre) = row.pre {
            if set.contains(&row.id) != set.contains(&pre) && rows.iter().any(|r| r.id == pre) {
                return Err(format!("Select both snapshots {pre} and {} to delete this pre/post pair.", row.id));
            }
        }
    }
    Ok(())
}
pub fn configs_args() -> Vec<String> {
    ["--csvout","--no-headers","list-configs","--columns",CONFIG_COLS].map(String::from).to_vec()
}
pub fn list_args(config: &str) -> Vec<String> {
    ["--csvout","--no-headers","--config",config,"list","--columns",SNAP_COLS].map(String::from).to_vec()
}
pub fn execute(program: &str, args: &[String]) -> Result<String, String> {
    let output = Command::new(program).args(args).env("LC_ALL", "C").stdin(Stdio::null()).output()
        .map_err(|e| format!("Could not start {program}: {e}"))?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        let stdout = String::from_utf8_lossy(&output.stdout);
        let detail = if stderr.trim().is_empty() { stdout.trim() } else { stderr.trim() };
        return Err(format!("Command failed ({}): {}", output.status, detail));
    }
    String::from_utf8(output.stdout).map_err(|_| "Snapper returned non-UTF-8 output.".into())
}

#[cfg(test)]
mod tests {
    use super::*;
    fn example() -> Vec<Snapshot> {
        parse_snapshots("0,single,,,root,,current,no,no,,\n1,single,,2026-12-19,root,,active,yes,yes,100,\n2,pre,,2026-12-19,root,number,\"description, quoted\",no,no,100,\n3,post,2,2026-12-19,root,number,\"line 1\nline 2\",no,no,100,\n4,single,,2026-12-19,root,number,important,no,no,100,important=yes\n").unwrap()
    }
    #[test] fn quoted_csv() { let r=example(); assert_eq!(r[1].description,"line 1\nline 2"); assert_eq!(r[2].description,"description, quoted"); }
    #[test] fn deletion_guards() { let r=example(); for id in [0,1,4,99] { assert!(check_delete(&r,&[id]).is_err()); } assert!(check_delete(&r,&[2]).is_err()); assert!(check_delete(&r,&[2,3]).is_ok()); assert!(check_delete(&r,&[2,2]).is_err()); }
    #[test] fn unknown_protection_fails_closed() { let mut r=example(); r[1].active.clear(); assert!(check_delete(&r,&[2,3]).is_err()); }
    #[test] fn malformed_csv_rejected() { assert!(parse_snapshots("1,single\n").is_err()); assert!(parse_configs("root,/\nroot,/home\n").is_err()); }
}

pub mod preferences;
