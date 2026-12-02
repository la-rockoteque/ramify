# Diagnosis: images show as binary text in the approvals window

## Symptom

An agent attaches a screenshot to a human gate with `ramify step ask <step> --file shot.png`. The approvals window shows the PNG as a page of replacement characters and control codes, not as a picture. The reviewer cannot see the mockup or the screenshot they must approve.

To reproduce: in any worktree with a work order, run `ramify step ask spec --file <a .png in the worktree>`, then `ramify step asked --json`. The file's entry is `{"path": "…/shot.png", "text": "�PNG\r\n\u001a\n…"}`.

## Risk

A reviewer approves a gate without seeing the picture it names, or must open the file outside the window. No data is lost.

## Root cause

- `cli/src/workflow.rs` `asked_json`: each file of the request is read with `std::fs::read` and turned into `String::from_utf8_lossy`, whatever its type. Every byte that is not UTF-8 becomes U+FFFD. The JSON then has no way to say that the file is an image.
- `app/approvals/renderer.js` `render`: each file goes to `window.markdown(shown.text)`, so the window can only draw text.
- `app/approvals/index.html`: the CSP is `img-src 'self'`, so even an `<img>` with a `data:` URL would be refused.

## Failing tests

- `cli/tests/approvals_images.rs`, `an_attached_image_reaches_the_approvals_window_as_an_image`: the PNG's entry has a `text` field, and no `image`.
- `test/approvals-window.js`, `an image file shows as an image, not as text`: the window draws no `<img>`, and the CSP has no `data:` in `img-src`.

Both are committed in `02ed998` and fail for these reasons.

## Fix

- In `asked_json`, a file with an image extension (`.png`, `.jpg`, `.jpeg`, `.gif`, `.webp`, `.svg`) gets an `image` field: a `data:` URL with its type and its bytes in base64. It has no `text` field. An image over 4 MB gets a `text` line that says so, in place of the image.
- The Python reference in `cli/tests/reference/libexec/workflow.py` gets the same rule, so the two stay alike.
- In the renderer, a file with `image` shows as `<img src alt>`, with `alt` set to the file path. Text files go through `markdown.js` as before.
- The CSP becomes `img-src 'self' data:`. No other directive changes.

An `<img>` never runs a script, so an SVG from a branch is safe to show this way.

## Known failures, not in scope

None. On `main` (`25332db`), `cargo test` in `cli` passes every test, and `node --test test/run-window.js test/app-launch.js` gives 5 pass, 0 fail.

## Lane

Hotfix. The change is small and stays inside the gate JSON and the window that reads it. Both are in this repo.
