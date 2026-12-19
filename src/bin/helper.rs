// Privileged entry point: no shell, arbitrary command execution or path arguments.
use snappergui::*;
use std::env;

fn run(args: &[String]) -> Result<String, String> {
    if args == ["configs"] { return execute(SNAPPER, &configs_args()); }
    let (op, rest) = args.split_first().ok_or("Missing operation.")?;
    let (config, tail) = rest.split_first().ok_or("Missing configuration.")?;
    if !valid_config(config) { return Err("Invalid configuration.".into()); }
    let configs = parse_configs(&execute(SNAPPER, &configs_args())?)?;
    if !configs.iter().any(|c| c.name == *config) { return Err("Configuration does not exist.".into()); }
    match (op.as_str(), tail) {
        ("list", []) => execute(SNAPPER, &list_args(config)),
        ("create", [description]) if valid_description(description) => {
            execute(SNAPPER, &["--config", config, "create", "--type", "single", "--description", description].map(String::from))
        }
        ("delete", ids) if !ids.is_empty() && ids.len() <= 100 => {
            let ids = ids.iter().map(|id| id.parse::<u32>().map_err(|_| "Invalid snapshot number.".to_owned())).collect::<Result<Vec<_>,_>>()?;
            let rows = parse_snapshots(&execute(SNAPPER, &list_args(config))?)?;
            check_delete(&rows, &ids)?;
            let mut command = vec!["--config".into(), config.clone(), "delete".into()];
            command.extend(ids.iter().map(u32::to_string));
            execute(SNAPPER, &command)
        }
        _ => Err("Unsupported operation or invalid arguments.".into()),
    }
}
fn main() {
    let args: Vec<_> = env::args().skip(1).collect();
    match run(&args) {
        Ok(out) => print!("{out}"),
        Err(e) => { eprintln!("{e}"); std::process::exit(1); }
    }
}
