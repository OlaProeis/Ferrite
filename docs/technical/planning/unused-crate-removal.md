# Unused direct dependencies removed (slice 1)

First cut from [`prd-dependency-cuts.md`](../../ai-workflow/prds/prd-dependency-cuts.md): drop crates nothing under `src/` references so the default Windows build compiles fewer packages. Full rationale and follow-up slices are in [`dependency-replacement-assessment.md`](dependency-replacement-assessment.md).

## Removed from `Cargo.toml`

| Crate | Why it was listed | What stayed |
| ----- | ----------------- | ----------- |
| **`krilla-svg`** | Planned for PDF Phase 4 vector Mermaid (`pdf-export-pipeline.md`) | **`krilla`** — PDF writer in `src/export/pdf/` |
| **`poll-promise`** | Optional egui async bridge; never referenced in Rust | **`tokio`** — still optional behind `async-workers` |

## Feature flag

```toml
async-workers = ["tokio"]
```

`async-workers` remains **off** the default feature set, so the default binary does not link `tokio`.

## Still in the default build

- **`krilla`** — native PDF export (`simple-text`, `raster-images`).
- **`tiny-skia`** — math preview pixmap rasterization (`src/markdown/math.rs`).

## Bringing `krilla-svg` back

When PDF export Phase 4 embeds Mermaid as vectors, re-add `krilla-svg` to `Cargo.toml` and wire SVG → PDF. HTML Mermaid continues to use `src/export/flowchart_svg.rs` without that crate. See [`pdf-export.md`](../viewers/pdf-export.md).