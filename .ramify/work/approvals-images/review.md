# Review: images in the approvals window

A fresh subagent reviewed the diff against `diagnose.md`. The fix matches the diagnosis item by item. It found no security issue. The base64 encoder is correct, and each test fails when its part of the fix is reverted. The findings and their fixes are below. After them, `cargo test` in `cli` passes every test, clippy has no warning, and `node --test` gives 6 pass, 0 fail.

| # | Severity | Where | Failure scenario | Fix |
|---|---|---|---|---|
| R1 | medium | `app/approvals/main.js` `maxBuffer`, `cli/src/workflow.rs` `asked_json` | `ramify gates --json` puts every gate into one output. Three 4 MB images go past the 16 MB `maxBuffer` once in base64. Node then kills the child, and the window shows « ramify gates exited 1 » and no gate at all. | The 4 MB limit is now a budget for all the images of one request. An image past it comes as a line of text. `maxBuffer` is now 64 MB, so about ten full requests fit. |
| R2 | low | `cli/src/workflow.rs` `asked_json` | Each 3 s poll read every image in full, also an image too large to send. | An image's size comes from `fs::metadata` first, and an image past the budget is never read. |
| R3 | nit | `cli/src/workflow.rs` `image_type` | A dotfile named `.png` was an image in Rust and text in the Python reference. | `Path::extension()`, as Python's `splitext`. |
| R4 | medium | tests | The fixture PNG tested one padding case of the base64 encoder. Nothing tested the size limit. | Unit tests `base64_matches_rfc_4648` (the RFC 4648 vectors) and `image_type_reads_the_extension_only`. Integration test `images_past_the_budget_of_a_request_come_as_a_line_of_text`: two images of 3 MB and 2 MB and an SVG, with an uppercase extension, compared with the reference. |
| R5 | low | tests | No test of an uppercase extension or an SVG. | Covered by the R4 integration test. |
| R6 | nit | `app/approvals/renderer.js:2` | The header comment said branch text reaches the DOM through `markdown.js` only. | It now names the `<img>` too. |

## Not changed

The reviewer's best fix for R1 sends paths only in `gates --json`, and loads one image at a time over a new IPC call. That is a larger change to the window's contract. The budget and the larger buffer fix the blank window without it.
