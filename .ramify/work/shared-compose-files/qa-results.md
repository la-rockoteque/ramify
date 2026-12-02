# Shared compose files QA results

The `audit` step wrote this file. The `qa` step settled Q15 and Q16.

## Acceptance criteria

| AC | Verdict | Code | Tests |
|---|---|---|---|
| AC1 | met | `cli/src/commands.rs` `ensure_containers`, `project_file_down`, `compose_services`; `cli/src/mem.rs` `mem`; `cli/src/dash.rs` `containers` | `one_file_up_runs_compose_as_before`, `one_file_shared_down_touches_no_container`, `one_file_mem_lists_no_container`, `parity.rs` |
| AC2 | met | `cli/src/commands.rs` `ensure_containers`, `services_down`, `compose_up`; `cli/src/config.rs` `ComposeFile::args` | `up_starts_only_the_extra_file_that_is_down`, `up_starts_only_the_project_file_that_is_down`, `extra_file_with_no_services_is_up` |
| AC3 | met | `cli/src/commands.rs` `ensure_containers` | `up_with_every_file_up_starts_nothing` |
| AC4 | met | `cli/src/config.rs` `Config::compose_files`, `compose_path` | `extra_file_paths_resolve_from_home_and_primary` |
| AC5 | met | `cli/src/dash.rs` `containers`, `extra_containers`, `compose_containers`; `cli/src/commands.rs` `status`, `dash_project`; `cli/src/mem.rs` `mem` | `dash_lists_extra_file_containers`, `status_and_mem_list_extra_file_containers` |
| AC6 | met | `cli/src/commands.rs` `shared_down`, `stop_containers` | `shared_down_containers_stops_each_file` |
| AC7 | met | `cli/src/commands.rs` `ensure_containers`, `compose_up` | `up_names_the_extra_file_that_fails` |
| AC8 | met | `README.md` command table and variable table, `examples/moship.conf` | Q13 |

## Audit fixes

Commit `c98e278` fixes three gaps:

- AC1 was partly met. With one file, `up` stopped at the first container that was down, so it made fewer `ps` calls than 0.10.3. It also ran `config --services` before `ps --services`. A project file that compose cannot read and that had running services did not start. `up` now makes the calls of 0.10.3, in the same order, with the same result.
- AC1 was partly met. With one file, `mem` printed a new containers section and called Docker. `mem` now lists containers only when `RAMIFY_COMPOSE_FILE` has an extra file.
- AC5 was partly met. `status` showed the state of each extra container, but not its memory. `status` now shows the memory too.

The audit also made three tests stricter. Each new assertion fails on the code before `c98e278`:

- `one_file_up_runs_compose_as_before` compares the whole Docker log with the calls of 0.10.3, for three cases: listed containers, compose services, and an unreadable project file.
- `status_and_mem_list_extra_file_containers` finds the memory on the line of the extra container. Before, the memory of `demo-db` let the test pass.
- `up_names_the_extra_file_that_fails` checks the exact log path, and checks that the log file exists.

## Cases

| Case | Step | Verdict | Evidence |
|---|---|---|---|
| Q1 | build | pass | `one_file_up_runs_compose_as_before` |
| Q2 | build | pass | `one_file_shared_down_touches_no_container` |
| Q3 | build | pass | `cargo test --manifest-path cli/Cargo.toml`: every suite passes, `parity.rs` 39 of 39, with no fixture change. `one_file_mem_lists_no_container` covers `mem` |
| Q4 | build | pass | `up_starts_only_the_extra_file_that_is_down` |
| Q5 | build | pass | `up_starts_only_the_project_file_that_is_down` |
| Q6 | build | pass | `up_with_every_file_up_starts_nothing` |
| Q7 | build | pass | `extra_file_paths_resolve_from_home_and_primary` |
| Q8 | build | pass | `dash_lists_extra_file_containers` |
| Q9 | build | pass | `status_and_mem_list_extra_file_containers` |
| Q10 | build | pass | `shared_down_containers_stops_each_file` |
| Q11 | build | pass | `up_names_the_extra_file_that_fails` |
| Q12 | build | pass | `extra_file_with_no_services_is_up` |
| Q13 | audit | pass | See Q13 below |
| Q14 | audit | pass | See Q14 below |
| Q15 | qa | pass | Run `20261202-101533-45780`: `up` prints `already up (shared)` for each file; `status` shows the 8 Penpot containers with their memory. Run `20261202-103831-33067`: `shared-down --containers` stops both files (10 containers exited); `up` on the running stack starts each file again under the projects `moship` and `penpot`, with one Penpot set; the volumes stay. `dash` and `mem` are not checked live: they read the primary config and the project registry, so Q8 and Q9 settle them |
| Q16 | qa (found) | fixed | `up_on_a_running_stack_starts_stopped_containers`. See Q16 below |

### Q13: the README and the example against the code

- `README.md`, command table, row `shared-down [--containers]`: it says that `--containers` stops the containers of each compose file with `docker compose stop`, never runs `down`, and keeps the volumes. `stop_containers` runs `compose [-p] -f <file> stop` for each file, and nothing else.
- `README.md`, variable table, row `RAMIFY_COMPOSE_FILE` / `RAMIFY_CONTAINERS`: it says that the variable takes several files separated by spaces, that the first file has a fixed project, and that each other file keeps its own project. It also gives the `~/` and relative path rules, the `up` rule and the stop rule. `Config::compose_files`, `compose_path` and `ensure_containers` do the same.
- `examples/moship.conf` lists `docker-compose.yml ~/penpot/docker-compose.yaml`, with a comment on the project file and on the stop rule.
- The help line in `cli/src/main.rs` agrees with the README row.
- `skills/ask-for-qa/SKILL.md` still says that containers run under a fixed compose project. That is true for the project file only. The file is outside the write set, so the audit did not change it.

### Q14: no destructive compose call, and a fixed `-p` for the project file

- The branch makes four compose calls: `up -d` in `compose_up`, `stop` in `stop_containers`, `ps` in `compose_services` and `compose_containers`, and `config --services` in `compose_services`. A scan of the added lines for `down`, `rm`, `-v` and `--volumes` finds only message text. The scan finds `shared-down` and `containers down`, so it does match.
- `ComposeFile::args` adds `-p <project>` only when `project` is set. `Config::compose_files` sets it for index 0 only. `config --services` uses `file_args_without_project`, as 0.10.3 did.
- `shared_down_containers_stops_each_file` checks `compose -p demo -f <project file> stop` and `compose -f <extra file> stop`, with no `down` and no `-v`.
- A side-by-side run compares the 0.10.3 release binary with the branch binary. Both used the fake `docker` of the tests, with one compose file. The scenarios are `up` with listed containers down, `up` with listed containers up, `up` with compose services down, `up` with every service up, `up` with an unreadable file, and `status`, `dash`, `mem` and `shared-down`. The Docker logs are the same. The output is the same, except for the live machine memory figures of `mem`.

### Q16: `up` on a running stack does not start stopped containers

- Found in QA run `20261202-102938-47726`. `shared-down --containers` stopped both compose files. The next `up` printed only the card, and the containers stayed down.
- Cause: `up` returns early through `card_with_smoke` when the stack answers. That path did not call `ensure_containers`.
- Fix: the early path now calls `ensure_containers` first. An error from it stops `up` with exit 1. The path for a new stack is unchanged, so the calls of 0.10.3 stay the same there.
- Test: `up_on_a_running_stack_starts_stopped_containers` writes an env file that `ping_ports` accepts, so `up` takes the early path. Before the fix the test found no `up -d` call. After it, the test finds `compose -p demo -f <project file> up -d` and `compose -f <extra file> up -d`.

### The `dash` and `mem` output of the QA run

In both QA runs, `dash` and `mem` showed no moship project. This is not a defect of the branch:

- `dash::projects` finds a project in the registry (`~/.claude/ramify/projects`), or in a state folder that holds a `primary` file. The registry does not list moship, and no state folder has a `primary` file for it.
- `Config::for_root` reads the config of the primary checkout. It does not read the `.ramify.conf` of the `ramify-qa` worktree, so `dash` cannot show the two files of that worktree.
- To check `dash` and `mem` live, the primary config of moship must list the two files, and moship must be in the registry.

## Checks

- `cargo test --manifest-path cli/Cargo.toml`: pass. Unit 14, `hooks.rs` 8, `parity.rs` 39, `prompt.rs` 36, `run_ask.rs` 1, `shared_compose.rs` 13. `prompt_is_fast_with_twenty_worktrees` fails at times under a load average of 40, on the code before and after Q16. The prompt does not call `up`.
- `cargo clippy --all-targets` in `cli/`: no warning.
- `ramify write-set .ramify/work/shared-compose-files/qa-plan.md`: the diff stays inside the write set.

**Yield:** 16 cases ran, 16 pass. QA found 1 defect (Q16) and the branch fixes it. The review added 5 cases (Q12b, Q17–Q20) for 9 findings. All pass: `shared_compose.rs` has 20 tests.
