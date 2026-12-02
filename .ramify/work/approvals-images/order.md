---
workflow: bug
lane: hotfix
branch: fix/approvals-images
tags: []
created: 2026-12-02
steps:
- {step: diagnose, date: '2026-12-02'}
- {step: fix, date: '2026-12-02'}
- {step: review, date: '2026-12-02'}
- {step: pr, date: '2026-12-02', note: '#70'}
---

# approvals-images

The approvals window shows an attached image as binary text, because the gate JSON reads every file as UTF-8. Images will come as `data:` URLs and show as pictures. See [diagnose.md](diagnose.md).
