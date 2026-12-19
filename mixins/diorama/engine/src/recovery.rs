//! A one-shot operator request scoped to an exact server and existing pin IDs.
//! The journal is separate from the map. Only server echoes populate the map.
use crate::{server, waypoint::{Kind, Waypoint, Waypoints}};
use std::{io::Write, path::PathBuf, time::{Duration, Instant}};

pub struct Recovery {
    path: PathBuf,
    todo: Vec<Waypoint>,
    after: Instant,
    sent: bool,
}

fn select(text: &str, address: &str, legacy: &[Waypoint]) -> Option<Vec<Waypoint>> {
    let mut lines = text.lines();
    if address.is_empty() || lines.next()? != format!("v1 {address}") { return None; }
    let mut ids = Vec::new();
    for line in lines {
        let (action, number) = line.split_once(' ')?;
        let id = number.parse::<u64>().ok()?;
        match action {
            "request" if !ids.contains(&id) => ids.push(id),
            "confirmed" | "conflict" => ids.retain(|i| *i != id),
            _ => return None,
        }
    }
    let mut todo = Vec::new();
    for id in ids {
        let mut matches = legacy.iter().filter(|w| w.kind == Kind::Manual && w.created == id);
        if let Some(w) = matches.next() && matches.next().is_none() {
            todo.push(w.clone());
        }
    }
    todo.reverse();
    Some(todo)
}

impl Recovery {
    pub fn load(ws: &Waypoints, address: &str) -> Option<Self> {
        let path = ws.path().with_file_name("waypoints.server-import-v1");
        if !path.symlink_metadata().ok()?.is_file() { return None; }
        let todo = select(&std::fs::read_to_string(&path).ok()?, address, ws.legacy())?;
        Some(Self { path, todo, after: Instant::now()+Duration::from_secs(3), sent:false })
    }

    // Only called while the normal edit queue is idle. After a timeout leave
    // unconfirmed work for reconnect and let the next snapshot settle first.
    pub fn next(&mut self, pins: &[Waypoint]) -> Result<Option<Waypoint>, &'static str> {
        if Instant::now() < self.after { return Ok(None); }
        while let Some(w) = self.todo.last() {
            let status = if pins.iter().any(|p| server::same(p,w)) {
                "confirmed"
            } else if pins.iter().any(|p| p.name.eq_ignore_ascii_case(&w.name)) {
                "conflict"
            } else {
                if self.sent { return Err("Waypoint recovery paused. Server did not confirm."); }
                server::command(None, Some(w), pins)?;
                self.sent = true;
                self.after = Instant::now()+Duration::from_secs(1);
                return Ok(Some(w.clone()));
            };
            std::fs::OpenOptions::new().append(true).open(&self.path)
                .and_then(|mut f| {
                    writeln!(f, "{status} {}", w.created)?;
                    f.sync_data()
                }).map_err(|_| "Could not record waypoint recovery")?;
            self.todo.pop();
            self.sent = false;
            if status == "conflict" { return Ok(None); }
        }
        Ok(None)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exact_server_only_and_deletions_stay_deleted() {
        let mut pin = Waypoint::new("One",[1,2,3],"minecraft:overworld",0);
        pin.created=5;
        let mut death=pin.clone();
        death.kind=Kind::Death;
        death.created=6;
        let pins=[pin,death];
        let req="v1 example\nrequest 5\nrequest 6\n";
        assert!(select(req,"another",&pins).is_none());
        assert_eq!(select(req,"example",&pins).unwrap().len(),1);
        for outcome in ["confirmed","conflict"] {
            assert!(select(&format!("{req}{outcome} 5\n"),"example",&pins).unwrap().is_empty());
        }
    }
    #[test]
    fn no_repeated_commands_without_echo() {
        let w=Waypoint::new("One",[1,2,3],"minecraft:the_nether",0);
        let mut job=Recovery{path:PathBuf::new(),todo:vec![w],after:Instant::now(),sent:false};
        assert!(job.next(&[]).unwrap().is_some());
        job.after=Instant::now();
        assert!(job.next(&[]).is_err());
    }
}
