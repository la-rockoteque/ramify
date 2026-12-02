//! Shared containers from several compose files. A fake `docker` first on `PATH` logs each call
//! and answers from fixture files keyed by the compose file's basename. No test calls Docker.
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const FAKE_DOCKER: &str = r#"#!/bin/sh
F=__FAKE__
echo "$*" >> "$F/docker.log"
case "$1" in
info) [ -f "$F/info.fail" ] && exit 1; exit 0 ;;
stats) shift 4; for n in "$@"; do echo "$n 123MiB / 1GiB"; done; exit 0 ;;
ps)
  n=$(echo "$3" | sed 's/^name=^//; s/\$$//')
  if grep -qx "$n" "$F/running-containers" 2>/dev/null; then
    case "$*" in *-q*) echo abc ;; *) echo "  $n  Up 1 hour" ;; esac
  fi
  exit 0 ;;
compose)
  file=""; prev=""
  for a in "$@"; do [ "$prev" = "-f" ] && file="$a"; prev="$a"; done
  key=$(basename "$file")
  case "$*" in
  *" config --services"*) [ -f "$F/$key.services" ] || { echo "no such file" >&2; exit 1; }; cat "$F/$key.services" ;;
  *" ps --services --status running"*) cat "$F/$key.running" 2>/dev/null ;;
  *" ps -a --format"*) [ -f "$F/$key.psfail" ] && { echo "no such file" >&2; exit 1; }; cat "$F/$key.containers" 2>/dev/null ;;
  *" up -d"*) [ -f "$F/$key.fail" ] && { echo boom >&2; exit 1; }; echo started ;;
  *" stop"*) [ -f "$F/$key.stopfail" ] && { echo boom >&2; exit 1; }; echo stopped ;;
  esac
  exit 0 ;;
esac
exit 0
"#;

struct Fixture {
    base: PathBuf,
    root: PathBuf,
    fake: PathBuf,
    home: PathBuf,
    state: PathBuf,
    registry: PathBuf,
}

fn temp(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("ramify-compose-{}-{name}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir.canonicalize().unwrap()
}

fn git(args: &[&str], cwd: &Path) {
    let status = Command::new("git")
        .args(args)
        .current_dir(cwd)
        .env("GIT_AUTHOR_NAME", "test")
        .env("GIT_AUTHOR_EMAIL", "test@example.com")
        .env("GIT_COMMITTER_NAME", "test")
        .env("GIT_COMMITTER_EMAIL", "test@example.com")
        .status()
        .expect("git runs");
    assert!(status.success(), "git {args:?} failed");
}

impl Fixture {
    fn new(name: &str, compose_file: &str, containers: &str) -> Self {
        let base = temp(name);
        let root = base.join("repo");
        let fake = base.join("fake");
        let home = base.join("home");
        let state = base.join("state");
        for dir in [&root, &fake, &home, &state] {
            fs::create_dir_all(dir).unwrap();
        }
        fs::create_dir_all(fake.join("bin")).unwrap();
        let script = fake.join("bin/docker");
        fs::write(
            &script,
            FAKE_DOCKER.replace("__FAKE__", &fake.to_string_lossy()),
        )
        .unwrap();
        Command::new("chmod")
            .arg("+x")
            .arg(&script)
            .status()
            .unwrap();
        git(&["init", "-q", "-b", "main"], &root);
        fs::write(
            root.join(".ramify.conf"),
            format!(
                "RAMIFY_SERVICES=\"web\"\nweb_port=47100\nweb_cmd='true'\nRAMIFY_MAX_SLOT=0\n\
                 RAMIFY_COMPOSE_PROJECT=demo\nRAMIFY_COMPOSE_FILE='{compose_file}'\n\
                 RAMIFY_CONTAINERS=\"{containers}\"\n"
            ),
        )
        .unwrap();
        git(&["add", "."], &root);
        git(&["commit", "-qm", "init"], &root);
        let registry = base.join("registry");
        fs::write(&registry, format!("{}\n", root.display())).unwrap();
        Fixture {
            base,
            root,
            fake,
            home,
            state,
            registry,
        }
    }

    /// A compose file's services, and which of them run.
    fn compose(&self, file: &str, services: &[&str], running: &[&str]) {
        fs::write(self.fake.join(format!("{file}.services")), lines(services)).unwrap();
        fs::write(self.fake.join(format!("{file}.running")), lines(running)).unwrap();
    }

    fn containers_of(&self, file: &str, rows: &[&str]) {
        fs::write(self.fake.join(format!("{file}.containers")), lines(rows)).unwrap();
    }

    fn running(&self, names: &[&str]) {
        fs::write(self.fake.join("running-containers"), lines(names)).unwrap();
    }

    fn fail_up(&self, file: &str) {
        fs::write(self.fake.join(format!("{file}.fail")), "").unwrap();
    }

    /// Makes the fake fail one call: `info.fail`, `<file>.stopfail` or `<file>.psfail`.
    fn fail(&self, marker: &str) {
        fs::write(self.fake.join(marker), "").unwrap();
    }

    /// An env file with no service port: `ping_ports` takes the stack as running.
    fn running_stack(&self) {
        let state = self.state.join("repo");
        fs::create_dir_all(&state).unwrap();
        fs::write(state.join("repo.env"), "SLOT=1\n").unwrap();
    }

    fn run(&self, args: &[&str]) -> Output {
        self.command(args).output().expect("ramify runs")
    }

    fn command(&self, args: &[&str]) -> Command {
        let path = format!(
            "{}:{}",
            self.fake.join("bin").display(),
            std::env::var("PATH").unwrap_or_default()
        );
        let mut command = Command::new(env!("CARGO_BIN_EXE_ramify"));
        command
            .args(args)
            .env("PATH", path)
            .env("HOME", &self.home)
            .env("RAMIFY_ROOT", &self.root)
            .env("RAMIFY_STATE_DIR", &self.state)
            .env("RAMIFY_REGISTRY", &self.registry)
            .env(
                "RAMIFY_HOME",
                Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap(),
            )
            .env("NO_COLOR", "1")
            .env_remove("RAMIFY_SHELL")
            .env_remove("RAMIFY_COMPOSE_FILE")
            .env_remove("RAMIFY_CONTAINERS")
            .env_remove("RAMIFY_COMPOSE_PROJECT");
        command
    }

    fn log(&self) -> Vec<String> {
        fs::read_to_string(self.fake.join("docker.log"))
            .unwrap_or_default()
            .lines()
            .map(str::to_string)
            .collect()
    }

    fn path(&self, relative: &str) -> String {
        self.root.join(relative).to_string_lossy().into_owned()
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.base);
    }
}

fn lines(items: &[&str]) -> String {
    items.iter().map(|item| format!("{item}\n")).collect()
}

fn text(output: &Output) -> String {
    format!(
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    )
}

fn ups(log: &[String]) -> Vec<&String> {
    log.iter().filter(|line| line.ends_with(" up -d")).collect()
}

#[test]
fn one_file_up_runs_compose_as_before() {
    // The whole docker log matches the calls of 0.10.3, in its order.
    let f = Fixture::new("q1", "project.yml", "demo-db demo-blob");
    f.running(&[]);
    f.run(&["up"]);
    let file = f.path("project.yml");
    let expected = vec![
        "info".to_string(),
        "ps --filter name=^demo-db$ --filter status=running -q".to_string(),
        "ps --filter name=^demo-blob$ --filter status=running -q".to_string(),
        format!("compose -p demo -f {file} up -d"),
    ];
    assert_eq!(f.log(), expected);

    let f = Fixture::new("q1-services", "project.yml", "");
    f.compose("project.yml", &["db", "blob"], &["db"]);
    f.run(&["up"]);
    let file = f.path("project.yml");
    let expected = vec![
        "info".to_string(),
        format!("compose -p demo -f {file} ps --services --status running"),
        format!("compose -f {file} config --services"),
        format!("compose -p demo -f {file} up -d"),
    ];
    assert_eq!(f.log(), expected);

    // As in 0.10.3, a project file that compose cannot read counts as up.
    let f = Fixture::new("q1-unreadable", "project.yml", "");
    let output = f.run(&["up"]);
    let file = f.path("project.yml");
    let expected = vec![
        "info".to_string(),
        format!("compose -p demo -f {file} ps --services --status running"),
        format!("compose -f {file} config --services"),
    ];
    assert_eq!(f.log(), expected);
    assert!(text(&output).contains("already up (shared)"), "{}", text(&output));
}

#[test]
fn one_file_mem_lists_no_container() {
    let f = Fixture::new("q3-mem", "project.yml", "demo-db");
    f.running(&["demo-db"]);
    let mem = text(&f.run(&["mem"]));
    assert!(!mem.contains("demo-db"), "{mem}");
    assert!(f.log().is_empty(), "log: {:?}", f.log());
}

#[test]
fn one_file_shared_down_touches_no_container() {
    let f = Fixture::new("q2", "project.yml", "demo-db");
    let output = f.run(&["shared-down"]);
    assert!(output.status.success(), "{}", text(&output));
    assert!(
        !f.log().iter().any(|line| line.contains("stop")),
        "log: {:?}",
        f.log()
    );
}

#[test]
fn up_starts_only_the_extra_file_that_is_down() {
    let f = Fixture::new("q4", "project.yml extra.yml", "demo-db");
    f.running(&["demo-db"]);
    f.compose("extra.yml", &["frontend", "backend"], &["frontend"]);
    f.run(&["up"]);
    let log = f.log();
    let expected = format!("compose -f {} up -d", f.path("extra.yml"));
    assert_eq!(ups(&log), vec![&expected], "log: {log:?}");
}

#[test]
fn up_starts_only_the_project_file_that_is_down() {
    let f = Fixture::new("q5", "project.yml extra.yml", "demo-db");
    f.running(&[]);
    f.compose("extra.yml", &["frontend"], &["frontend"]);
    f.run(&["up"]);
    let log = f.log();
    let expected = format!("compose -p demo -f {} up -d", f.path("project.yml"));
    assert_eq!(ups(&log), vec![&expected], "log: {log:?}");
}

#[test]
fn up_with_every_file_up_starts_nothing() {
    let f = Fixture::new("q6", "project.yml extra.yml", "demo-db");
    f.running(&["demo-db"]);
    f.compose(
        "extra.yml",
        &["frontend", "backend"],
        &["backend", "frontend"],
    );
    let output = f.run(&["up"]);
    assert!(ups(&f.log()).is_empty(), "log: {:?}", f.log());
    assert_eq!(
        text(&output).matches("already up (shared)").count(),
        2,
        "{}",
        text(&output)
    );
}

#[test]
fn extra_file_paths_resolve_from_home_and_primary() {
    let f = Fixture::new(
        "q7",
        "project.yml ~/x/extra.yml y/extra2.yml /abs/extra3.yml",
        "demo-db",
    );
    f.running(&["demo-db"]);
    for file in ["extra.yml", "extra2.yml", "extra3.yml"] {
        f.compose(file, &["svc"], &["svc"]);
    }
    f.run(&["up"]);
    let log = f.log().join("\n");
    let home = format!("-f {}/x/extra.yml ", f.home.display());
    let primary = format!("-f {} ", f.path("y/extra2.yml"));
    assert!(log.contains(&home), "log: {log}");
    assert!(log.contains(&primary), "log: {log}");
    assert!(log.contains("-f /abs/extra3.yml "), "log: {log}");
}

#[test]
fn dash_lists_extra_file_containers() {
    let f = Fixture::new("q8", "project.yml extra.yml", "demo-db");
    f.running(&["demo-db"]);
    f.compose("extra.yml", &["frontend", "db"], &["frontend"]);
    f.containers_of(
        "extra.yml",
        &["penpot-frontend-1 running", "penpot-db-1 exited"],
    );
    let output = f.run(&["dash"]);
    let out = text(&output);
    assert!(out.contains("penpot-frontend-1 up 123 MB"), "{out}");
    assert!(out.contains("penpot-db-1 DOWN"), "{out}");
    assert!(out.contains("demo-db up 123 MB"), "{out}");
}

#[test]
fn status_and_mem_list_extra_file_containers() {
    let f = Fixture::new("q9", "project.yml extra.yml", "demo-db");
    f.running(&["demo-db"]);
    f.compose("extra.yml", &["frontend"], &["frontend"]);
    f.containers_of("extra.yml", &["penpot-frontend-1 running"]);
    let status = text(&f.run(&["status"]));
    assert!(status.contains("penpot-frontend-1  up  123 MB"), "{status}");
    let mem = text(&f.run(&["mem"]));
    assert!(
        mem.lines()
            .any(|line| line.contains("penpot-frontend-1") && line.contains("123 MB  up")),
        "{mem}"
    );
}

#[test]
fn shared_down_containers_stops_each_file() {
    let f = Fixture::new("q10", "project.yml extra.yml", "demo-db");
    let output = f.run(&["shared-down", "--containers"]);
    assert!(output.status.success(), "{}", text(&output));
    let log = f.log();
    let stops: Vec<&String> = log.iter().filter(|line| line.ends_with(" stop")).collect();
    let project = format!("compose -p demo -f {} stop", f.path("project.yml"));
    let extra = format!("compose -f {} stop", f.path("extra.yml"));
    assert_eq!(stops, vec![&project, &extra], "log: {log:?}");
    assert!(
        !log.iter()
            .any(|line| line.contains(" down") || line.contains(" -v")),
        "log: {log:?}"
    );
}

#[test]
fn up_names_the_extra_file_that_fails() {
    let f = Fixture::new("q11", "project.yml extra.yml", "demo-db");
    f.running(&["demo-db"]);
    f.compose("extra.yml", &["frontend"], &[]);
    f.fail_up("extra.yml");
    let output = f.run(&["up"]);
    let out = text(&output);
    assert!(!output.status.success(), "{out}");
    assert!(out.contains(&f.path("extra.yml")), "{out}");
    let log = f.state.join("repo/repo.compose-1.log");
    assert!(out.contains(&log.to_string_lossy().to_string()), "{out}");
    assert!(log.is_file(), "no log at {}", log.display());
}

#[test]
fn extra_file_that_compose_cannot_read_is_an_error() {
    let f = Fixture::new("q12", "project.yml extra.yml", "demo-db");
    f.running(&["demo-db"]);
    let output = f.run(&["up"]);
    let out = text(&output);
    assert!(!output.status.success(), "{out}");
    assert!(out.contains(&f.path("extra.yml")), "{out}");
    // The message carries what compose said, not a guess.
    assert!(out.contains("no such file"), "{out}");
    assert!(ups(&f.log()).is_empty(), "log: {:?}", f.log());
}

#[test]
fn extra_file_with_no_services_is_an_error() {
    let f = Fixture::new("r3", "project.yml extra.yml", "demo-db");
    f.running(&["demo-db"]);
    f.compose("extra.yml", &[], &[]);
    let output = f.run(&["up"]);
    let out = text(&output);
    assert!(!output.status.success(), "{out}");
    assert!(out.contains(&format!("{} names no service", f.path("extra.yml"))), "{out}");
    assert!(ups(&f.log()).is_empty(), "log: {:?}", f.log());
}

#[test]
fn up_on_a_running_stack_starts_stopped_containers() {
    // Found in QA: after `shared-down --containers`, `up` on a running stack showed only the card.
    let f = Fixture::new("q16", "project.yml extra/extra.yml", "demo-db");
    f.compose("extra.yml", &["app"], &[]);
    f.running(&[]);
    f.running_stack();
    let output = f.run(&["up"]);
    let project = f.path("project.yml");
    let extra = f.path("extra/extra.yml");
    let ups = ups(&f.log()).into_iter().cloned().collect::<Vec<_>>();
    assert_eq!(
        ups,
        vec![
            format!("compose -p demo -f {project} up -d"),
            format!("compose -f {extra} up -d"),
        ],
        "{}",
        text(&output)
    );
}

#[test]
fn up_on_a_running_stack_with_docker_down_still_shows_the_card() {
    let f = Fixture::new("r1a", "project.yml", "demo-db");
    f.running_stack();
    f.fail("info.fail");
    let output = f.run(&["up"]);
    let out = text(&output);
    assert!(output.status.success(), "{out}");
    assert!(out.contains("warning: Docker is not running"), "{out}");
    assert!(out.contains("repo"), "no card: {out}");
    assert!(!f.state.join("repo/repo.errors").exists(), "{out}");
}

#[test]
fn one_file_running_stack_with_containers_up_starts_nothing() {
    let f = Fixture::new("r1b", "project.yml", "demo-db demo-blob");
    f.running(&["demo-db", "demo-blob"]);
    f.running_stack();
    let output = f.run(&["up"]);
    assert!(output.status.success(), "{}", text(&output));
    let checks: Vec<String> = f
        .log()
        .into_iter()
        .filter(|line| !line.starts_with("stats"))
        .collect();
    assert_eq!(
        checks,
        vec![
            "info".to_string(),
            "ps --filter name=^demo-db$ --filter status=running -q".to_string(),
            "ps --filter name=^demo-blob$ --filter status=running -q".to_string(),
        ],
        "{}",
        text(&output)
    );
}

#[test]
fn shared_down_containers_exits_1_when_a_stop_fails() {
    let f = Fixture::new("r2", "project.yml extra.yml", "demo-db");
    f.fail("extra.yml.stopfail");
    let output = f.run(&["shared-down", "--containers"]);
    let out = text(&output);
    assert_eq!(output.status.code(), Some(1), "{out}");
    assert!(out.contains(&f.path("extra.yml")), "{out}");
    // The other file still stops.
    let project = format!("compose -p demo -f {} stop", f.path("project.yml"));
    assert!(f.log().contains(&project), "log: {:?}", f.log());
}

#[test]
fn status_shows_an_unreadable_extra_file_as_down() {
    let f = Fixture::new("r5", "project.yml extra.yml", "demo-db");
    f.fail("extra.yml.psfail");
    let output = f.run(&["status"]);
    let out = text(&output);
    assert!(
        out.lines()
            .any(|line| line.contains(&f.path("extra.yml")) && line.contains("DOWN")),
        "{out}"
    );
}

#[test]
fn extra_file_under_home_resolves_under_primary_without_home() {
    let f = Fixture::new("r6", "project.yml ~/x/extra.yml", "demo-db");
    f.running(&["demo-db"]);
    f.compose("extra.yml", &["app"], &["app"]);
    let output = f.command(&["up"]).env_remove("HOME").output().expect("ramify runs");
    let expected = format!("compose -f {} config --services", f.path("x/extra.yml"));
    assert!(f.log().contains(&expected), "log: {:?}\n{}", f.log(), text(&output));
}

#[test]
fn status_lists_a_container_once_when_both_lists_name_it() {
    let f = Fixture::new("r7", "project.yml extra.yml", "demo-db penpot-frontend-1");
    f.running(&["demo-db", "penpot-frontend-1"]);
    f.containers_of("extra.yml", &["penpot-frontend-1 running", "penpot-backend-1 running"]);
    let output = f.run(&["status"]);
    let out = text(&output);
    assert_eq!(out.matches("penpot-frontend-1").count(), 1, "{out}");
    assert!(out.contains("penpot-backend-1"), "{out}");
}
