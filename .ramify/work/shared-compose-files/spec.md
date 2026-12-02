# Spec: shared containers from several compose files

## Problem

A project can use shared containers from more than one compose file. In moship, `docker-compose.yml`
holds the database and Azurite. Penpot, the mockup provider, has its own `~/penpot/docker-compose.yaml`.
Today ramify reads one `RAMIFY_COMPOSE_FILE` only. Penpot containers in `RAMIFY_CONTAINERS` show in `dash`
and `mem`, but `up` cannot start them, and `up` runs the wrong compose file while Penpot is down.
No ramify command stops shared containers, so the user stops Penpot by hand to free memory.

## Behaviour

1. `RAMIFY_COMPOSE_FILE` takes one or more compose files, separated by spaces.
   - A relative path is relative to the primary checkout. A path that starts with `~/` is relative to `HOME`.
     An absolute path stays as it is.
   - The first file is the project file. It keeps today's behaviour: a fixed project
     (`RAMIFY_COMPOSE_PROJECT`, default the project name), and the `RAMIFY_CONTAINERS` check.
   - Each other file is an extra file. ramify passes no `-p` for it, so compose uses the file's own
     `name:` or its folder name. The containers that already run under that project stay the same set.
2. `ramify up` checks each file alone, and runs `docker compose up -d` only for a file with a service down.
   - Project file: the check is today's check.
   - Extra file: every service of `docker compose -f <file> config --services` must run.
   - States: `already up (shared)` per file, `starting <file>…`, or an error that names the file and its log.
3. `ramify status`, `ramify dash` and `ramify mem` show the running containers of each extra file,
   with their memory, next to `RAMIFY_CONTAINERS`. The user does not list them by name.
4. `ramify shared-down --containers` stops the shared containers too, with `docker compose stop`
   for each file, after it stops the shared services. It never runs `down` and never removes a volume.
   Without `--containers`, `shared-down` behaves as today.

## Acceptance criteria

- AC1: Given `RAMIFY_COMPOSE_FILE='docker-compose.yml'` only, `up`, `status`, `dash`, `mem` and
  `shared-down` behave exactly as in 0.10.3, with one exception: `up` on a running stack also
  checks the shared containers and starts the ones that are down. A failed check there is a
  warning, and the card still shows. *(Amended at review. It needs the user's OK.)*
- AC2: Given two files and the second file's services stopped, when `ramify up` runs, then it runs
  `docker compose -f <second> up -d` with no `-p`, and does not run compose for the first file.
- AC3: Given two files with all services running, when `ramify up` runs, then it runs no
  `docker compose up` and prints `already up (shared)` for each file.
- AC4: Given an extra file `~/penpot/docker-compose.yaml`, then ramify resolves it under `HOME`.
  Given a relative extra file, then ramify resolves it under the primary checkout.
- AC5: Given an extra file whose containers run, when `ramify dash`, `status` or `mem` runs, then each
  container shows with its state and memory. No name for them is in `RAMIFY_CONTAINERS`.
- AC6: When `ramify shared-down --containers` runs, then it runs `docker compose stop` once per file,
  with `-p` only for the project file, and never `down`.
- AC7: Given `docker compose up` fails for an extra file, then `up` stops with an error that names
  that file and the log path.
- AC8: The README variable table and `examples/moship.conf` describe several files and `--containers`.

## Out of scope

- A separate start command for the shared containers.
- Starting a compose file only on demand, for example Penpot only at the spec step.
- `prune` and `reap` behaviour.
- The desktop app.

## Open questions

- Q1: Must `ramify up` start Penpot every time it is down? Penpot uses about 2.3 GB. Proposal: yes,
  `up` starts every listed file. To keep it off, leave it out of `RAMIFY_COMPOSE_FILE`.
- Q2: Must `shared-down` stop containers only with `--containers` (proposal), or always?

## Lane

Standard. The change extends a configuration contract (`RAMIFY_COMPOSE_FILE`), and other sessions
depend on the shared containers.
