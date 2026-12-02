---
workflow: feature
lane: standard
branch: feat/shared-compose-files
tags: []
created: 2026-12-02
steps:
- {step: spec, date: '2026-12-02'}
- {step: qa-plan, date: '2026-12-02'}
- {step: build, date: '2026-12-02'}
- {step: audit, date: '2026-12-02'}
- {step: qa, date: '2026-12-02'}
- {step: review, date: '2026-12-02'}
- {step: pr, date: '2026-12-02', note: '#69'}
---

# shared-compose-files

`RAMIFY_COMPOSE_FILE` takes several compose files, so a project can share containers from another
compose file, for example Penpot. `ramify up` starts each file that has a service down, the
dashboards show each file's containers, and `shared-down --containers` stops them to free memory.
See [spec.md](spec.md).
