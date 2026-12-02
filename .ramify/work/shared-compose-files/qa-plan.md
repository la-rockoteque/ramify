# Shared compose files QA plan

The automated cases are Rust tests in `cli/tests/shared_compose.rs`. Each test puts a fake
`docker` script first on `PATH`. The fake logs each call to a file and answers
`ps`, `compose ps --services` and `compose config --services` from fixture files. No test
calls the real Docker. `RAMIFY_STATE_DIR` and `HOME` point at a temp folder.

| Case | AC | Risk | Check | Settled by |
|---|---|---|---|---|
| Q1 | AC1 | high | `one_file_up_runs_compose_as_before`: one file, container down → one `compose -p <project> -f <file> up -d`, the same call as 0.10.3 | build |
| Q2 | AC1 | high | `one_file_shared_down_touches_no_container`: `shared-down` without `--containers` makes no `compose stop` call | build |
| Q3 | AC1 | medium | The existing `cargo test` suites and the `parity.rs` tests pass with no change to their fixtures | build |
| Q4 | AC2 | high | `up_starts_only_the_extra_file_that_is_down`: project file up, extra file down → one `compose -f <extra> up -d` with no `-p`, no compose call for the project file | build |
| Q5 | AC2 | high | `up_starts_only_the_project_file_that_is_down`: the reverse case, the project file down and the extra file up | build |
| Q6 | AC3 | medium | `up_with_every_file_up_starts_nothing`: no `up -d` call, and `already up (shared)` once per file | build |
| Q7 | AC4 | medium | `extra_file_paths_resolve_from_home_and_primary`: `~/x/compose.yaml` goes under `HOME`, `y/compose.yml` under the primary checkout, `/abs/compose.yml` stays | build |
| Q8 | AC5 | medium | `dash_lists_extra_file_containers`: the extra file's running containers show in `dash` with state and memory, and none is in `RAMIFY_CONTAINERS` | build |
| Q9 | AC5 | low | `status_and_mem_list_extra_file_containers` | build |
| Q10 | AC6 | high | `shared_down_containers_stops_each_file`: one `compose -p <project> -f <first> stop` and one `compose -f <extra> stop`, never `down`, never `-v` | build |
| Q11 | AC7 | medium | `up_names_the_extra_file_that_fails`: the fake fails `up -d` for the extra file → exit not 0, the error names the file and the log path | build |
| Q12 | AC2 | medium | `extra_file_that_compose_cannot_read_is_an_error`: an extra file that `config --services` cannot read is an error that names the file and gives the compose message, not a silent pass. *(Renamed at review.)* | build |
| Q12b | AC2 | medium | `extra_file_with_no_services_is_an_error`: an extra file with no service is an error that names the file *(added at review)* | build |
| Q13 | AC8 | low | Read the README table, the `shared-down` row and `examples/moship.conf` against the code | audit |
| Q14 | AC1–AC7 | high | Read the diff: no path runs `compose down`, `rm` or `-v`; the project file keeps its fixed `-p` | audit |
| Q17 | AC1 | high | `up_on_a_running_stack_with_docker_down_still_shows_the_card` and `one_file_running_stack_with_containers_up_starts_nothing` *(added at review)* | build |
| Q18 | AC6 | high | `shared_down_containers_exits_1_when_a_stop_fails` *(added at review)* | build |
| Q19 | AC5 | medium | `status_shows_an_unreadable_extra_file_as_down` and `status_lists_a_container_once_when_both_lists_name_it` *(added at review)* | build |
| Q20 | AC4 | low | `extra_file_under_home_resolves_under_primary_without_home` *(added at review)* | build |
| Q15 | AC2, AC5, AC6 | high | On this machine with moship: set `RAMIFY_COMPOSE_FILE='docker-compose.yml ~/penpot/docker-compose.yaml'` and remove the Penpot names from `RAMIFY_CONTAINERS`. `ramify dash` shows the Penpot containers. `shared-down --containers` stops Penpot and the moship containers. `ramify up` in a moship worktree starts them again under the projects `moship` and `penpot`, with no second Penpot set. Run it only when no other session uses `moship-db` | qa |

## Write set

Amended at review: `skills/ask-for-qa/SKILL.md` joins the write set. It needs the user's OK.

```text
cli/src/*.rs
cli/tests/shared_compose.rs
README.md
examples/moship.conf
# Deviation at review: the skill text named one fixed compose project. Other skills stay outside.
skills/ask-for-qa/SKILL.md
.ramify/work/shared-compose-files/*
!cli/tests/reference/*
!src/*
!app/*
!hooks/*
```
