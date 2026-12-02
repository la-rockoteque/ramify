# Shared compose files review

A `code-reviewer` agent read the branch diff, `spec.md`, `qa-plan.md` and `qa-results.md`. It did
not write the code. Its verdict was "not ready for PR", because of F1 and F2. The branch fixes
every finding below. No finding is waived.

## Findings

| Id | Severity | File:line | Scenario | Fix | Commit |
|---|---|---|---|---|---|
| F1 | major | `cli/src/commands.rs:1256` | One compose file and a running stack: `up` runs `docker info` and `docker ps`, which 0.10.3 did not. With Docker down, `up` exits 1, writes an error and shows no card for a healthy stack. The parity evidence came before the Q16 fix | The check on a running stack stays, because it is the Q16 fix. A failed check there is a warning: no error file, the card shows, exit 0. AC1 is amended to say so. Tests `up_on_a_running_stack_with_docker_down_still_shows_the_card` and `one_file_running_stack_with_containers_up_starts_nothing` (the exact call log) | `da99034`, `14c6721` |
| F2 | major | `cli/src/commands.rs:996` | `shared-down --containers` exits 0 when a `compose stop` fails, so a caller thinks the memory is free | `stop_containers` returns false on a failure, and `shared_down` exits 1. The other files still stop. Test `shared_down_containers_exits_1_when_a_stop_fails` | `da99034` |
| F3 | minor | `cli/src/commands.rs:1647` | An unreadable extra file says "it names no service" and drops the compose message. The empty-services branch has no test | Two errors: an unreadable file gives the compose stderr, and a file with no service says `<path> names no service`. Test `extra_file_with_no_services_is_an_error`. The renamed test also checks the compose message | `da99034` |
| F4 | minor | `cli/tests/shared_compose.rs` | The test `extra_file_with_no_services_is_up` asserts that `up` fails | Renamed to `extra_file_that_compose_cannot_read_is_an_error`, in the test and in `qa-plan.md` | `da99034`, `14c6721` |
| F5 | minor | `cli/src/dash.rs:360` | A missing extra file, or Docker down, makes the extra containers vanish from `dash`, `status` and `mem` | A failed `compose ps` gives one row with the file path, down. Test `status_shows_an_unreadable_extra_file_as_down` | `da99034` |
| F6 | minor | `cli/src/config.rs:218` | With `HOME` unset, `~/x.yml` resolves under the current directory. A path with a space cannot work | Without `HOME`, `~/` resolves under the primary checkout. The README row states that a path cannot contain a space. Test `extra_file_under_home_resolves_under_primary_without_home` | `da99034`, `72a8ba7` |
| F7 | minor | `README.md:677`, `examples/moship.conf`, `cli/src/dash.rs:336` | A Penpot name kept in `RAMIFY_CONTAINERS` shows twice, and `up` runs the project file for nothing while Penpot is down | The README row and the example say to list only the project file's containers. `extra_rows` drops a name that `RAMIFY_CONTAINERS` already lists. Test `status_lists_a_container_once_when_both_lists_name_it` | `da99034`, `72a8ba7` |
| F8 | minor | `skills/ask-for-qa/SKILL.md:35` | The skill says that the containers run under one fixed compose project, which is now true only for the first file | New text: the first file has a fixed project, each other file keeps its own, and `shared-down --containers` stops them with `compose stop`. The write set takes this file as a deviation | `72a8ba7`, `14c6721` |
| F9 | minor | `cli/tests/shared_compose.rs:183` | The tests leave `ramify-compose-*` folders in the temp folder | `Drop` on `Fixture` removes its base folder | `da99034` |
| N1 | nit | `cli/src/commands.rs` | `file_args_without_project` has one caller and repeats `ComposeFile::args` | Removed. The call builds `ComposeFile { project: None, ..file.clone() }` | `da99034` |
| N2 | nit | `cli/src/commands.rs:1612` | `compose_services` returns a tuple | It returns the struct `ComposeServices` | `da99034` |
| N3 | nit | `cli/src/commands.rs:104` | `status` reads the containers in two loops | Kept: the `RAMIFY_CONTAINERS` loop keeps the 0.10.3 output (AC1) | — |
| N4 | nit | `order.md` | The `qa` step entry was not committed | Committed | `96ac484` |

## Checks after the fixes

- `cargo test --manifest-path cli/Cargo.toml`: pass. Unit 14, `hooks.rs` 8, `parity.rs` 39,
  `prompt.rs` 36, `run_ask.rs` 1, `shared_compose.rs` 20.
- On the sources before the fixes, 7 of the new or changed tests fail. The call-log test
  `one_file_running_stack_with_containers_up_starts_nothing` passes on both, because it pins the
  0.10.3 calls.
- `cargo clippy --all-targets` in `cli/`: no warning.
- `ramify write-set qa-plan.md`: the diff stays inside the write set.
- The release binary is rebuilt.

## Needs the user's OK

1. **AC1 amendment.** With one compose file, `up` on a running stack now checks the shared
   containers and starts the ones that are down. That is one `docker info` and one `docker ps`
   for each container. A failed check is a warning. 0.10.3 made no Docker call on that path.
2. **Write-set amendment.** `skills/ask-for-qa/SKILL.md` joins the write set, and the line
   `!skills/*` goes. Any other skill file stays outside the allowed paths.
