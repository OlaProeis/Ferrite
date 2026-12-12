# Comrak `default-features = false`

Slice 2 from [`prd-dependency-cuts.md`](../../ai-workflow/prds/prd-dependency-cuts.md). Comrak **0.22** ships default features **`cli`** and **`syntect`**. Ferrite only uses the library parser and HTML adapter APIs—not the comrak binary or comrak’s built-in Syntect highlighter.

## `Cargo.toml`

```toml
comrak = { version = "0.22", default-features = false }
```

Do **not** enable `cli`, `syntect`, or `shortcodes`. Do not bump to comrak 1.0 in this slice.

If a patch release hides `Plugins` or `SyntaxHighlighterAdapter` behind a feature, pin `=0.22.0` or enable only the feature that exports them—never turn `cli` back on to fix a compile error.

## What leaves the tree

With defaults off, comrak no longer depends on **`clap`**, **`syntect`** (as a comrak dependency), **`shell-words`**, or **`xdg`**. Ferrite still depends on **`clap`** directly until the CLI replacement task; `cargo tree -i clap` should show only `ferrite`.

Unconditional comrak deps (`regex`, `slug`, etc.) remain.

## APIs Ferrite still uses

| Area | Symbols |
| ---- | ------- |
| Preview / math / PDF | `parse_document`, `Arena`, `Options` (`src/markdown/parser.rs`, `math.rs`, `export/pdf/render.rs`) |
| HTML export | `Options`, `Plugins`, `markdown_to_html_with_plugins`, `SyntaxHighlighterAdapter` (`src/export/html.rs`) |

HTML syntax coloring is **`FerriteHtmlHighlighter`**: Ferrite’s own **`syntect`** + **`two-face`**, wired through comrak’s adapter trait—not comrak’s `syntect` feature.

GFM options (tables, task lists, footnotes, strikethrough, etc.) are set on Ferrite’s `Options` instances; they do not require comrak default features.

## Regression test

`export::html::tests::comrak_minimal_features_html_export_gfm_and_syntax` builds a document with a GFM table, a task-list checkbox, a footnote, and a fenced Rust block, then asserts table markup, checkbox input, footnote section, and syntect `<span style="…">` output from the adapter.

## Related

- [`dependency-replacement-assessment.md`](dependency-replacement-assessment.md) — full comrak rationale and follow-on (fancy-regex / Oniguruma).
- [`unused-crate-removal.md`](unused-crate-removal.md) — prior dependency-cut slice.