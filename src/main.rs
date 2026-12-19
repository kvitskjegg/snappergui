use slint::{ComponentHandle, ModelRc, VecModel};
use snappergui::*;
use std::{collections::{BTreeMap, BTreeSet}, path::Path, sync::{Arc, Mutex}, thread};
slint::include_modules!();

#[derive(Default)]
struct State {
    configs: Vec<Config>,
    current: String,
    rows: Vec<Snapshot>,
    selected: BTreeSet<u32>,
    pending: Vec<u32>,
    query: String,
    ascending: bool,
    loaded: bool,
    demo: bool,
    helper: bool,
    demo_rows: BTreeMap<String, Vec<Snapshot>>,
}
type Shared = Arc<Mutex<State>>;
#[derive(Clone)]
enum Job { Refresh, List, Create(String), Delete(Vec<u32>) }
struct Loaded { configs: Option<Vec<Config>>, current: String, rows: Vec<Snapshot>, message: String, warning: bool }

fn backend(helper: bool, op: &str, args: &[String]) -> Result<String, String> {
    if helper {
        let mut command = vec![HELPER.to_owned(), op.to_owned()];
        command.extend_from_slice(args);
        execute("/usr/bin/pkexec", &command)
    } else {
        match op {
            "configs" => execute(SNAPPER, &configs_args()),
            "list" => execute(SNAPPER, &list_args(&args[0])),
            _ => Err("Install the Polkit helper before modifying snapshots.".into()),
        }
    }
}
fn fetch_configs(helper: bool) -> Result<Vec<Config>, String> { parse_configs(&backend(helper, "configs", &[])?) }
fn fetch_rows(helper: bool, config: &str) -> Result<Vec<Snapshot>, String> {
    if config.is_empty() { return Ok(vec![]); }
    parse_snapshots(&backend(helper, "list", &[config.into()])?)
}
fn default_config(configs: &[Config], current: &str) -> String {
    configs.iter().find(|c| c.name == current)
        .or_else(|| configs.iter().find(|c| c.name == "root"))
        .or_else(|| configs.first()).map(|c| c.name.clone()).unwrap_or_default()
}
fn live_job(job: Job, mut current: String, helper: bool) -> Result<Loaded, String> {
    let mut configs = None;
    let mut message = String::new();
    let mut warning = false;
    match job {
        Job::Refresh => {
            let cs = fetch_configs(helper)?;
            current = default_config(&cs, &current);
            configs = Some(cs);
        }
        Job::List => {}
        Job::Create(description) => {
            if !valid_description(&description) { return Err("Enter a non-empty description, up to 1024 bytes, without control characters.".into()); }
            backend(helper, "create", &[current.clone(), description])?;
            message = "Snapshot created.".into();
        }
        Job::Delete(ids) => {
            let mut args = vec![current.clone()];
            args.extend(ids.iter().map(u32::to_string));
            match backend(helper, "delete", &args) {
                Ok(_) => message = format!("Deleted {} snapshot(s).", ids.len()),
                Err(e) => { message = format!("Deletion failed; list refreshed if possible. {e}"); warning = true; }
            }
        }
    }
    let rows = fetch_rows(helper, &current).map_err(|e| if message.is_empty() { e } else { format!("{message} Refresh failed: {e}") })?;
    if message.is_empty() { message = if current.is_empty() { "No Snapper configurations found.".into() } else { format!("{} snapshots loaded.", rows.iter().filter(|r| r.id != 0).count()) }; }
    Ok(Loaded { configs, current, rows, message, warning })
}
fn demo_job(job: Job, state: &mut State) -> Result<Loaded, String> {
    let mut configs = None;
    let mut current = state.current.clone();
    if matches!(&job, Job::Refresh) {
        configs = Some(vec![Config { name: "root".into(), subvolume: "/".into() }, Config { name: "home".into(), subvolume: "/home".into() }]);
        current = default_config(configs.as_ref().unwrap(), &current);
    }
    let rows = state.demo_rows.entry(current.clone()).or_default();
    let message = match job {
        Job::Create(description) => {
            if !valid_description(&description) { return Err("Enter a valid description.".into()); }
            let id = rows.iter().map(|r| r.id).max().unwrap_or(0) + 1;
            rows.push(Snapshot { id, kind: "single".into(), pre: None, date: "Demo".into(), user: "demo".into(), cleanup: "".into(), description, active: "no".into(), default: "no".into(), used: "".into(), userdata: "".into() });
            "Demo snapshot created.".to_owned()
        }
        Job::Delete(ids) => { check_delete(rows, &ids)?; rows.retain(|r| !ids.contains(&r.id)); format!("Deleted {} demo snapshot(s).", ids.len()) }
        _ => "Demo snapshots loaded.".into(),
    };
    Ok(Loaded { configs, current, rows: rows.clone(), message, warning: false })
}
fn render(ui: &MainWindow, state: &State) {
    ui.set_configs(ModelRc::new(VecModel::from(state.configs.iter().map(|c| ConfigRow { name: c.name.as_str().into(), path: c.subvolume.as_str().into() }).collect::<Vec<_>>())));
    ui.set_active_config(state.current.as_str().into());
    ui.set_active_path(state.configs.iter().find(|c| c.name == state.current).map(|c| c.subvolume.as_str()).unwrap_or("").into());
    ui.set_loaded(state.loaded && !state.current.is_empty());
    ui.set_can_write(state.helper || state.demo);
    ui.set_demo(state.demo);
    let query = state.query.to_lowercase();
    let mut rows = state.rows.iter().filter(|r| {
        query.is_empty() || format!("{} {} {} {} {} {} {}",r.id,r.kind,r.date,r.user,r.cleanup,r.description,r.protection().unwrap_or("")).to_lowercase().contains(&query)
    }).collect::<Vec<_>>();
    if state.ascending { rows.sort_by_key(|r| r.id); } else { rows.sort_by_key(|r| std::cmp::Reverse(r.id)); }
    let rows = rows.into_iter().map(|r| SnapRow {
        number: r.id.to_string().into(), kind: r.kind.as_str().into(), date: r.date.as_str().into(), user: r.user.as_str().into(), cleanup: r.cleanup.as_str().into(),
        used: r.size_display().into(), description: r.description.replace('\n'," ").into(),
        protection: r.protection().unwrap_or("").into(), selected: state.selected.contains(&r.id)
    }).collect::<Vec<_>>();
    ui.set_snapshots(ModelRc::new(VecModel::from(rows)));
    ui.set_total(if state.loaded { state.rows.iter().filter(|r| r.id != 0).count().to_string().into() } else { "—".into() });
    ui.set_protected_count(if state.loaded { state.rows.iter().filter(|r| r.id != 0 && r.protection().is_some()).count().to_string().into() } else { "—".into() });
    ui.set_selection_count(state.selected.len().to_string().into());
    ui.set_selected_count(state.selected.len() as i32);
}
fn start(ui: &MainWindow, shared: &Shared, job: Job) {
    if ui.get_busy() { return; }
    ui.set_busy(true);
    ui.set_error(false);
    ui.set_status("Working…".into());
    let (current, helper, demo) = {
        let mut state = shared.lock().unwrap();
        state.loaded = false;
        state.selected.clear();
        state.pending.clear();
        let res = (state.current.clone(), state.helper, state.demo);
        render(ui, &state);
        res
    };
    let weak = ui.as_weak();
    let shared = shared.clone();
    // Only the worker performs system operations; all UI changes are dispatched to the event loop.
    thread::spawn(move || {
        let result = if demo { demo_job(job, &mut shared.lock().unwrap()) } else { live_job(job, current, helper) };
        let _ = slint::invoke_from_event_loop(move || {
            if let Some(ui) = weak.upgrade() {
                let mut state = shared.lock().unwrap();
                match result {
                    Ok(data) => {
                        if let Some(cs) = data.configs { state.configs = cs; }
                        state.current = data.current;
                        state.rows = data.rows;
                        state.loaded = true;
                        ui.set_status(data.message.into());
                        ui.set_error(data.warning);
                    }
                    Err(error) => {
                        state.rows.clear();
                        state.loaded = false;
                        ui.set_status(error.into());
                        ui.set_error(true);
                    }
                }
                render(&ui, &state);
                ui.set_busy(false);
            }
        });
    });
}
fn main() -> Result<(), slint::PlatformError> {
    let demo = std::env::args().any(|a| a == "--demo");
    let mut state = State { demo, helper: Path::new(HELPER).is_file() && Path::new("/usr/bin/pkexec").is_file(), ..State::default() };
    if demo {
        let root = parse_snapshots("0,single,,,root,,current,no,no,,\n1,single,,2026-12-18 11:30:00,root,,Initial system,yes,yes,73000000,\n140,single,,2026-12-19 10:00:00,root,timeline,Automatic snapshot,no,no,8200000,\n141,pre,,2026-12-19 13:42:00,root,number,zypper dup,no,no,19000000,\n142,post,141,2026-12-19 13:45:00,root,number,zypper dup,no,no,14000000,\n143,single,,2026-12-19 14:10:00,root,,Before configuration changes,no,no,1200000,\n").unwrap();
        let home = parse_snapshots("0,single,,,root,,current,no,no,,\n12,single,,2026-12-19 09:00:00,root,timeline,Home snapshot,no,no,1000000,\n").unwrap();
        state.demo_rows.insert("root".into(), root); state.demo_rows.insert("home".into(), home);
    }
    let shared = Arc::new(Mutex::new(state));
    let ui = MainWindow::new()?;
    // The saved dimensions are logical pixels, so the compositor may
    // constrain them appropriately on a different screen.
    let prefs_path = preferences::path(demo);
    let prefs = preferences::Preferences::load(prefs_path.as_deref());
    ui.global::<Theme>().set_index(prefs.theme);
    ui.set_initial_width(prefs.width as f32);
    ui.set_initial_height(prefs.height as f32);
    ui.window().set_size(slint::LogicalSize::new(prefs.width as f32, prefs.height as f32));
    let close_weak = ui.as_weak();
    ui.window().on_close_requested(move || {
        if let (Some(window), Some(path)) = (close_weak.upgrade(), prefs_path.as_deref()) {
            let current = preferences::Preferences {
                theme: window.global::<Theme>().get_index(),
                width: window.get_saved_width(),
                height: window.get_saved_height(),
            };
            if let Err(e) = current.save(path) {
                eprintln!("Could not save SnapperGUI preferences: {e}");
            }
        }
        slint::CloseRequestResponse::HideWindow
    });
    render(&ui, &shared.lock().unwrap());
    macro_rules! callback {
        ($method:ident, |$window:ident, $model:ident $(, $arg:ident)*| $body:block) => {{
            let weak = ui.as_weak();
            let shared = shared.clone();
            ui.$method(move |$($arg),*| {
                if let Some(ui) = weak.upgrade() {
                    let state = &shared;
                    (|$window: &MainWindow, $model: &Shared| $body)(&ui, state)
                }
            });
        }};
    }
    callback!(on_refresh, |ui, state| { start(ui, state, Job::Refresh); });
    callback!(on_choose_config, |ui, state, name| {
        if ui.get_busy() { return; }
        {
            let mut s = state.lock().unwrap();
            if !s.configs.iter().any(|c| c.name == name.as_str()) { return; }
            s.current = name.to_string(); s.rows.clear(); s.loaded = false; s.query.clear();
        }
        ui.set_query("".into());
        start(ui, state, Job::List);
    });
    callback!(on_search, |ui, state, query| {
        let mut s = state.lock().unwrap();
        s.query = query.to_string(); s.selected.clear(); render(ui, &s);
    });
    callback!(on_sort, |ui, state, ascending| { let mut s = state.lock().unwrap(); s.ascending = ascending; render(ui, &s); });
    callback!(on_select_row, |ui, state, number| {
        if ui.get_busy() { return; }
        let Ok(id) = number.as_str().parse::<u32>() else { return; };
        let mut s = state.lock().unwrap();
        if !s.loaded || !s.rows.iter().any(|r| r.id == id && r.protection().is_none()) { return; }
        if !s.selected.remove(&id) {
            if s.selected.len() >= 100 { ui.set_status("Select at most 100 snapshots.".into()); ui.set_error(true); return; }
            s.selected.insert(id);
        }
        render(ui, &s);
    });
    callback!(on_clear_selection, |ui, state| { let mut s = state.lock().unwrap(); s.selected.clear(); render(ui, &s); });
    callback!(on_create, |ui, state, description| {
        if !ui.get_loaded() || !ui.get_can_write() { return; }
        if !valid_description(description.as_str()) { ui.set_status("Enter a valid snapshot description.".into()); ui.set_error(true); return; }
        start(ui, state, Job::Create(description.trim().to_owned()));
    });
    callback!(on_request_delete, |ui, state| {
        if ui.get_busy() || !ui.get_loaded() || !ui.get_can_write() { return; }
        let mut s = state.lock().unwrap();
        let ids = s.selected.iter().copied().collect::<Vec<_>>();
        if let Err(e) = check_delete(&s.rows, &ids) { ui.set_status(e.into()); ui.set_error(true); return; }
        ui.set_delete_summary(format!("Delete {} snapshot(s): {}.", ids.len(), ids.iter().map(u32::to_string).collect::<Vec<_>>().join(", ")).into());
        s.pending = ids;
        ui.set_dialog(2);
    });
    callback!(on_confirm_delete, |ui, state| {
        if ui.get_busy() || !ui.get_loaded() || !ui.get_can_write() { return; }
        let ids = {
            let mut s = state.lock().unwrap();
            let ids = std::mem::take(&mut s.pending);
            if let Err(e) = check_delete(&s.rows, &ids) { ui.set_status(e.into()); ui.set_error(true); return; }
            ids
        };
        start(ui, state, Job::Delete(ids));
    });
    start(&ui, &shared, Job::Refresh);
    ui.run()
}
