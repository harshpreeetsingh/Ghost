use anyhow::{Result, ensure};
fn main() -> Result<()> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    if args.is_empty() || args[0] == "--help" {
        println!("{}", include_str!("../README.md"));
        return Ok(());
    }
    run(&args)
}

use rusqlite::Connection;
use std::{
    collections::HashMap,
    fs,
    process::Command,
    time::{Duration, UNIX_EPOCH},
};
fn ready(last: Option<&String>, now: &str, done: bool) -> bool {
    !done && last.is_some_and(|s| s == now)
}
fn lock_dispatcher(path: &std::path::Path) -> Result<fs::File> {
    let file = fs::OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(false)
        .open(path)?;
    file.try_lock().map_err(|err| {
        anyhow::anyhow!(
            "cannot acquire dispatcher lock {path:?} (another watcher may be running): {err}"
        )
    })?;
    Ok(file)
}

fn internal_file(path: &std::path::Path, workdir: &std::path::Path) -> bool {
    path.parent() == Some(workdir)
        && matches!(
            path.file_name().and_then(|n| n.to_str()),
            Some(
                "ghost.sqlite"
                    | "ghost.sqlite.lock"
                    | "ghost.sqlite-wal"
                    | "ghost.sqlite-shm"
                    | "ghost.sqlite-journal"
            )
        )
}
fn run(a: &[String]) -> Result<()> {
    ensure!(a.len() == 3, "see --help");
    let workdir = fs::canonicalize(".")?;
    let root = fs::canonicalize(&a[0])?;
    let exe = fs::canonicalize(&a[2])?;
    ensure!(
        root.is_dir() && exe.is_file(),
        "expected a directory and executable"
    );
    // Hold this handle across the handler invocation and the delivery commit.
    let _guard = lock_dispatcher(std::path::Path::new("ghost.sqlite.lock"))?;
    let db = Connection::open("ghost.sqlite")?;
    db.execute_batch("CREATE TABLE IF NOT EXISTS sent(k TEXT PRIMARY KEY)")?;
    let mut prev = HashMap::new();
    loop {
        let mut next = HashMap::new();
        for e in fs::read_dir(&root)? {
            let Ok(e) = e else { continue };
            let p = e.path();
            if !e.file_type().is_ok_and(|t| t.is_file())
                || p.extension().and_then(|x| x.to_str()) != Some(&a[1])
                || internal_file(&p, &workdir)
            {
                continue;
            }
            let Ok(m) = e.metadata() else { continue };
            let key = format!(
                "{p:?}:{}:{}",
                m.len(),
                m.modified()?
                    .duration_since(UNIX_EPOCH)
                    .map(|t| t.as_nanos() as i128)
                    .unwrap_or_else(|e| -(e.duration().as_nanos() as i128))
            );
            let done =
                db.query_row("SELECT EXISTS(SELECT 1 FROM sent WHERE k=?)", [&key], |r| {
                    r.get(0)
                })?;
            if ready(prev.get(&p), &key, done) {
                if Command::new(&exe)
                    .arg(&p)
                    .status()
                    .is_ok_and(|s| s.success())
                {
                    db.execute("INSERT OR IGNORE INTO sent VALUES(?)", [&key])?;
                } else {
                    eprintln!("Retrying {p:?}")
                }
            }
            next.insert(p, key);
        }
        prev = next;
        std::thread::sleep(Duration::from_secs(2));
    }
}
#[test]
fn stable_only() {
    let k = "stamp".to_owned();
    assert!(!ready(None, &k, false));
    assert!(!ready(Some(&k), "edit", false));
    assert!(ready(Some(&k), &k, false));
    assert!(!ready(Some(&k), &k, true))
}

#[test]
fn lock_is_exclusive_until_drop() -> Result<()> {
    let path = std::env::temp_dir().join(format!("ghost-test-{}.lock", std::process::id()));
    let first = lock_dispatcher(&path)?;
    assert!(lock_dispatcher(&path).is_err());
    drop(first);
    drop(lock_dispatcher(&path)?);
    fs::remove_file(path)?;
    Ok(())
}

#[test]
fn only_dispatcher_artifacts_in_workdir_are_reserved() {
    let dir = std::path::Path::new("queue");
    for name in [
        "ghost.sqlite",
        "ghost.sqlite.lock",
        "ghost.sqlite-wal",
        "ghost.sqlite-shm",
        "ghost.sqlite-journal",
    ] {
        assert!(internal_file(&dir.join(name), dir));
        assert!(!internal_file(&dir.join("inbox").join(name), dir));
    }
    assert!(!internal_file(&dir.join("ghost.sqlite.pdf"), dir));
}
