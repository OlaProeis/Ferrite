# Ferrite — Local media and two-way file links (PRD)

> **Status:** Ready for a cyclopsctl queue. Not started.
> **Version target:** v0.3.2. Ships in that tag. Sequenced after wave 1 in [`docs/v0.3.2-plan.md`](../../v0.3.2-plan.md). Does not wait on LSP, the FerriteEditor crate, the Mermaid crate, or the comrak 1.0 bump.
> **Consumers:** Human review, then one cyclopsctl task per section 8.
> **Related, unchanged:** YouTube `{{video https://…}}` ([video-embed-parsing.md](../../technical/markdown/video-embed-parsing.md), [video-embed-rendering.md](../../technical/markdown/video-embed-rendering.md)). Note-to-note backlinks stay stem-matched. The local graph stays a v0.3.3 candidate ([prd-local-graph.md](prd-local-graph.md)) and still draws notes, not attachments.

## 1. Overview

One markdown note can hold text, still images, animated images, video, and audio. Dropping a file into the note copies it beside the note and inserts markdown that the rendered view can show. A link to any of those files is written once, in a note. The backlinks panel then shows the other direction: which notes point at that file.

The link lives in the markdown. An mp4, png, or mp3 has nowhere to store a return link, and this release does not write one into the media file. "Two-way" means Ferrite computes the reverse list, the same way the backlinks panel already does for `[[Other note]]`.

### Why this shape

| Choice | Decision |
|--------|----------|
| Where files go | Copy into `assets/` beside the saved note, else the workspace `assets/`. Same helper as images (`assets_dir_for_write`). The note folder stays portable. A link to the original external path is not inserted. |
| Size | Refuse the copy when the file is larger than **512 MiB**. Toast, insert nothing. The copy stays on the UI thread, matching image drop. No background worker in this release. |
| Image syntax | Keep `![](assets/…)`. New still-image extensions use that same insert. |
| Video / audio syntax | Own paragraph: `{{video assets/clip.mp4}}` and `{{audio assets/talk.mp3}}`. Same braced family as YouTube. A wikilink or markdown link to the file is a link, not a player. |
| Playback | Reuse the existing wry child WebView. Ferrite serves a local HTML page with `<video controls>` or `<audio controls>`. No ffmpeg, gstreamer, rodio, or mpv. |
| Inline vs card | Inline for `mp4`, `webm`, `mp3`, `wav`, `ogg`, `m4a`. Every other dropped audio/video extension still copies and still links, and the rendered view shows a card that opens the OS player. |
| Two-way key | A media file is keyed by its workspace-relative path, extension included. Note backlinks stay keyed by filename stem. `photo.png` and `photo.md` do not share a key. |
| What "link" means | An image embed, a local `{{video}}` / `{{audio}}`, a markdown link, or a wikilink whose target resolves to a known media file. The reverse row is the source note. |

## 2. Goals

- Dropping a still image in the extended set copies it and inserts `![](assets/…)`, and the rendered view draws it.
- A multi-frame GIF or animated WebP dropped or written as `![](…)` plays in Rendered and Split. A single-frame file stays one texture.
- Dropping a video or audio file copies it and inserts `{{video …}}` or `{{audio …}}` as its own paragraph. The rendered view plays the inline extensions and shows an Open card for the rest.
- Any note in a workspace can point at any of those files with an embed, a wikilink, or a markdown link. The backlinks panel lists, for each file this note uses, the other notes that point at the same file. Clicking one of those notes opens it.
- From the file tree, a media file can show the notes that point at it, and clicking a note opens that note.
- YouTube embeds, note-to-note backlinks, image paste, and the existing image extensions keep working.

## 3. Non-goals

- **Timestamps and block anchors.** A sentence does not point at 01:23 in a video, and a video does not point back at a character range. The reverse row is the note that contains the link.
- **Links stored inside the media file,** sidecars, or a database. The index is rebuilt from markdown the way `BacklinkIndex` already is.
- **Drawing a graph.** No attachment nodes on the local graph. That PRD stays as written.
- **AVIF, HEIC / HEIF, SVG, PSD, camera RAW, DDS, OpenEXR, HDR.** AVIF needs the `image` crate's `avif-native` feature and libdav1d. SVG would bring a renderer back after `krilla-svg` left the tree. Those are separate decisions.
- **A new media stack.** No ffmpeg, gstreamer, libmpv, rodio, or symphonia.
- **Remote files.** `http` / `https` images stay unloaded. `{{video}}` with an http URL stays the YouTube allowlist. A remote mp4 is not a local file.
- **Vimeo or any second remote provider.**
- **Transcoding, trimming, recording, playlists, or a media library browser.**
- **Base64 video or audio in HTML or PDF export.**
- **Changing note-to-note matching.** Stems, the 50-file on-demand scan, and "fenced code is still scanned" stay as they are for notes. This PRD adds a second map. It does not rewrite the note extractor's fence rules.
- **Opening video or audio bytes in a text tab.**

## 4. Current state (verified in code, 2026-12-08)

### 4.1 Image drop

`FerriteApp::is_supported_image` (`src/app/file_ops.rs`) accepts `png`, `jpg`, `jpeg`, `gif`, `webp`. `handle_dropped_files` copies those through `copy_dropped_image_to_assets` and inserts `![](assets/{filename})` via `markdown_image_link_for_asset`. The filename is `{YYYYMMDD-HHMMSS}-{stem}.{ext}` (`generate_unique_image_filename`), de-duplicated by `unique_asset_dest_path`.

`assets_dir_for_write` (`src/path_utils.rs`) is the note's sibling `assets/` when the tab has a path, otherwise the workspace `assets/`. An untitled tab with no workspace gets Save As (`assets_dir_or_prompt_save`). It must not create `assets/` in the process working directory.

Anything that is not an image and not a document extension is ignored. An `mp4` or `mp3` drop does nothing.

### 4.2 Image decode

`Cargo.toml` has `image = { version = "0.25", default-features = false, features = ["png", "jpeg", "gif", "webp", "bmp"] }`. `load_image_texture` (`src/markdown/editor.rs`) uses `image::load_from_memory` and `to_rgba8()`, which is a single frame. Animated GIF and animated WebP therefore show frame 0.

`FileType::from_extension` (`src/state.rs`) treats `png`, `jpg`, `jpeg`, `gif`, `webp`, `bmp` as images, so those can open as an image tab. `bmp` is in that list and in the `image` features, and it is absent from the drop allowlist. HTML export `guess_mime` (`src/export/html.rs`) knows png, jpeg, gif, webp, bmp, and svg.

The `image` crate's format features include `tiff`, `ico`, `tga`, and `qoi` as pure-Rust decoders. GIF frames come from `image::codecs::gif::GifDecoder` plus `AnimationDecoder::into_frames`. Animated WebP is `image::codecs::webp::WebPDecoder` (`has_animation`, and the same `AnimationDecoder` impl). Do not enable `avif` / `avif-native`.

### 4.3 Video

`{{video URL}}` on its own paragraph becomes `MarkdownNodeType::VideoEmbed` (`src/markdown/video_embed.rs`). The URL must be `http` or `https`. Trusted hosts are YouTube. The rendered view plays those in a wry child WebView that loads a Ferrite relay page (`ferrite-video://`). Other windows, a failed WebView, and untrusted hosts show a thumbnail that opens the browser. Width and height params round-trip through `source_text`. Bare YouTube URLs stay links.

There is no `{{audio}}` syntax and no local-path branch. A filesystem path fails the http URL parse.

### 4.4 Links and backlinks

`extract_links_from_content` (`src/state.rs`) collects `[[target]]`, `[[target|label]]`, and `[text](….md)` / `.markdown` that are not `http`, `https`, or `#` anchors. `BacklinkIndex` maps a lowercased stem with `.md` stripped to `BacklinkEntry { source_path, display_name }`. Image embeds are not entries. `![](assets/photo.png)` does not make `photo.png` a backlink target.

`BacklinksPanel` (`src/ui/backlinks_panel.rs`) is one flat list of notes that link to the active note. The file tree context menu (`src/ui/file_tree.rs`) already has "Open with system default".

`resolve_wikilink_target` (`src/app/file_ops.rs`) tries the exact path before it appends `.md`. A wikilink that resolves to an image can open an image tab (`FileType::is_image`). Video and audio are not a `FileType`. They are not in `EXTERNAL_OPEN_EXTENSIONS`. A file-tree open of an mp4 can fall through to the text loader. This release closes that hole for the extensions in section 5.3.

## 5. Functional requirements

### 5.1 More still images

**Behavior.**

- Enable `image` features `tiff`, `ico`, `tga`, and `qoi`. Leave `bmp` enabled. Leave `avif` off.
- Drop allowlist, `FileType::from_extension`, and HTML `guess_mime` accept:

  `png`, `jpg`, `jpeg`, `gif`, `webp`, `bmp`, `tif`, `tiff`, `ico`, `tga`, `qoi`

- A dropped file in that set uses the existing copy and `![](assets/…)` insert. Clipboard paste stays PNG.
- `load_image_texture` decodes these through `image::load_from_memory`. A file the crate rejects shows the existing broken-image path. It does not panic.
- MIME strings: `image/bmp`, `image/tiff`, `image/x-icon`, `image/x-tga`, `image/qoi`. Unknown stays `application/octet-stream`.

### 5.2 Animated GIF and animated WebP

**Behavior.**

- When the resolved image is a GIF or WebP with more than one frame, decode with `GifDecoder` or `WebPDecoder` and `AnimationDecoder::into_frames`.
- Play frames in Rendered and Split by swapping one egui texture on a repaint timer. Use each frame's delay. Treat a delay under 16 ms as 16 ms. Treat a missing or zero delay as 100 ms.
- Cap the decoded animation at **32 frames** and **16 MiB** of RGBA, whichever comes first. Over the cap, show frame 0 and do not allocate the rest.
- A one-frame GIF or WebP uses the existing single-texture path.
- The animation cache key includes the resolved path and the file mtime. A failed decode uses the existing fail cache and shows the broken image. Do not log once per frame.
- Preview lock still paints the animation. Click-to-edit still edits the parent block's markdown, not the frames.

### 5.3 Drop video and audio

**Behavior.**

- Known video extensions: `mp4`, `webm`, `mkv`, `mov`, `avi`, `m4v`.
- Known audio extensions: `mp3`, `wav`, `ogg`, `m4a`, `flac`, `aac`, `opus`, `wma`.
- On drop of one of those files onto a document window, use the image save rules: `assets_dir_for_write`, Save As when the tab has nowhere to write, toast `image_paste.save_document_first` (or one shared "save the note first" string) when the user declines.
- If `metadata.len()` is greater than 512 × 1024 × 1024, do not copy and do not insert. Toast a new locale string that names the limit.
- Otherwise copy with the image filename helper. Turn ASCII whitespace in the stem into `-` before the copy, so the inserted path is one token. Then `unique_asset_dest_path`.
- Insert at the caret, as its own paragraph:
  - video → `{{video assets/{filename}}}`
  - audio → `{{audio assets/{filename}}}`
  - The path is relative, forward slashes, and is the `assets/` prefix the image insert already uses (`markdown_image_link_for_asset`'s directory, without the `![]()` wrapper).
- If the caret is on a non-empty line, put a newline before and after the braced line so the paragraph parser sees only that line. Record one undo step, same as `insert_asset_image_markdown`.
- A drop that mixes a folder and files keeps today's rule: the folder wins and opens as a workspace. Images in the same drop still follow section 5.1. Documents still open as tabs. Unknown files stay ignored.
- `FileType::Video` and `FileType::Audio` cover the extensions above. `open_file_smart_in_window` does not read those bytes into a tab. A file-tree click on one selects it for the media backlink list in section 5.7. "Open with system default" still launches the OS app.

### 5.4 Parse local `{{video}}` and `{{audio}}`

**Behavior.**

- Extend the post-pass in `src/markdown/video_embed.rs`. A paragraph whose entire text is `{{video …}}` or `{{audio …}}` becomes an embed leaf. Mixed text on the line stays a paragraph, same as YouTube.
- `{{video https://…}}` is unchanged, including width and height and `source_text` round-trip.
- A local target is the next token after `video` or `audio`. It is not required to parse as an `http` URL. Optional `width=` / `height=` tokens apply to local video with the same clamp (`1..=8192`) as YouTube. `{{audio}}` stores width and height in `source_text` and does not use them.
- New AST:
  - Local video stays `MarkdownNodeType::VideoEmbed` with a provider that is neither YouTube nor "untrusted remote". Add `VideoProvider::Local`. `url` holds the raw path token. `trusted` stays false at parse time. The sandbox decision is section 5.5.
  - Audio is `MarkdownNodeType::AudioEmbed` with the path token and `source_text`. Do not route audio through the YouTube renderer.
- `serialize_node` writes `source_text` unchanged.
- `javascript:`, `file:`, and other schemes are not local paths. They do not become a WebView. A token that starts with a scheme and a colon is ignored by the local branch and falls through to today's URL parser.

### 5.5 Play in the rendered view

**Behavior.**

- Resolve a local video or audio path with the same order as `resolve_local_image_path`: percent-decode, then the note directory, the workspace root, then a bare filename under `assets/`.
- After `canonicalize`, the path must sit inside the canonical note directory or the canonical workspace root. A path that escapes (`..`, a symlink out of the root, an absolute path outside) does not get a WebView. Show the card from the last bullet.
- Inline playback when the extension is `mp4`, `webm`, `mp3`, `wav`, `ogg`, or `m4a`, a WebView can be created, and this is the primary window. Secondary windows show the card, matching YouTube's primary-window rule.
- The page Ferrite serves is local HTML, on the existing custom-protocol pattern in `src/markdown/video_render.rs`. The document contains one `<video controls>` or `<audio controls>` whose `src` is that protocol. The protocol serves only the one resolved file for that embed. It rejects `..`, a second path, and any http navigation. YouTube's relay and allowlist stay on their own route.
- Reuse the YouTube overlay rules that already exist: hide the child WebView while a modal covers it, and do not let the WebView keep keyboard focus when the pointer is outside the embed.
- Local video honors `width` / `height` and the existing drag-resize write-back. Audio is a single control row, about two text rows tall, full content width. It has no resize handle.
- When the extension is not in the inline set, the WebView cannot be created, the file fails the sandbox check, or this is not the primary window: paint a card with the filename and an Open action that launches the OS default app. The card is also the failure path if playback cannot start. Do not leave a blank rect. Linux YouTube Error 153 is a different bug and is not this card's problem. Local media still attempts the WebView on Linux.
- Raw view shows the braced source. Split shows the player or card in the preview pane and the source in the raw pane.

### 5.6 Two-way index

**Behavior.**

- Add a second map on `BacklinkIndex`, beside the note-stem map. Key: lowercase workspace-relative path with forward slashes and the extension kept, when the file is inside the workspace. With no workspace, key: lowercase path relative to the source note's directory. No stem stripping. `assets/clip.mp4` and `assets/clip.md` are different keys. `notes/a/photo.png` and `notes/b/photo.png` are different keys.
- A markdown file contributes a media entry when a link target resolves to a file whose extension is in the section 5.1 or 5.3 sets. Count all of these:
  - `![alt](path)` image embeds
  - local `{{video path}}` and `{{audio path}}`
  - `[label](path)` when `path` is not `http`, `https`, or a `#` anchor
  - `[[path]]` and `[[path|label]]`
- Resolution uses the source file's directory and the workspace root, then the sandbox check in section 5.5. A target that does not resolve to a file on disk is still indexed if it is a relative media path (the file may show up later). Store the key from the normalized relative path in that case. Do not index `http` targets.
- Rebuild and incremental update use the same moments as the note index (`scan_on_demand` under about 50 files, `build_from_files` / `update_file` above that). Scanning a note file collects note targets and media targets in one read.
- `get_backlinks` for notes is unchanged. New lookup: media backlinks for one key, and the list of media keys referenced by one source file.
- The note extractor's handling of fenced code is unchanged. Media links inside fences are whatever that extractor would see if someone later unifies the scans. Implement the media scan with the same "do not skip fences" behavior so the two scans do not disagree. Document it in the technical note. Do not "fix" fences in this release.

### 5.7 Show both directions

**Behavior.**

- The backlinks panel keeps the current list: notes that link to the active note.
- Under it, a second list titled with a new locale string (English: "Files in this note"). One row per media key the active note references. The row shows the filename. Under it, or on a second line, the other notes that reference that same key, excluding the active note. Zero other notes shows a muted "Only this note" line. Clicking another note sets `BacklinksPanelOutput.navigate_to` to that note, the same click the note list already uses.
- With no workspace, the file list still comes from the active buffer. Each file's reverse list is only this note, because there is no other markdown to scan. That matches note backlinks, which also need a workspace to see other files.
- File tree: for a `FileType::Video`, `Audio`, or `Image` file, add a context-menu item next to "Open with system default". It focuses the backlinks panel on that file and lists the notes that reference its media key. Clicking a note opens the note. A normal click on video or audio does not open a text tab (section 5.3). A normal click on an image may still open the image tab, as it does today.
- Locale strings go in the English catalog and the other shipped catalogs, the same way preview strings do.

### 5.8 Clicking a link to a media file

**Behavior.**

- `[[assets/clip.mp4]]` and `[clip](assets/clip.mp4)` render as links, not as players. Playback stays on the braced embed and on `![]()`.
- Activating that link resolves the target. If the active note contains an embed of that file, scroll the rendered view to the first such embed. If it does not, and the target is video or audio, show the file-tree backlink list for that file and do not load the bytes. If the target is an image, keep opening the image tab.
- A wikilink that resolves to a markdown note stays on today's open-the-note path.

### 5.9 Export

**Behavior.**

- HTML export of a local image keeps today's image path, including the new MIME types when images are embedded.
- HTML export of a local `{{video}}` / `{{audio}}` emits `<video src="…" controls>` or `<audio src="…" controls>` with the relative asset path. Do not base64-embed the bytes. Do not point the tag at an absolute path outside the export's file tree. If the file fails the sandbox check, emit the braced source as text.
- PDF export writes the filename as text. No player.
- YouTube export behavior stays as it is.

## 6. Acceptance

Saved note, Rendered view, default settings, unless a row says otherwise.

| Setup | Pass |
|-------|------|
| Drop `photo.bmp`, `scan.tiff`, `icon.ico`, `picture.tga`, `pixel.qoi` | Each inserts `![](assets/…)` and draws in Rendered. Undo removes the insert. |
| Drop `anim.gif` (3 frames, under the cap) | The picture changes frame. A one-frame gif stays still. |
| Drop `clip.mp4` and `talk.mp3` | The note contains `{{video assets/…mp4}}` and `{{audio assets/…mp3}}` on their own lines. Rendered shows a player for each. Raw shows the braces. |
| Drop `movie.mkv` and `song.flac` | The braces are inserted. Rendered shows a card. Open launches the OS app. |
| Drop a video larger than 512 MiB | No file is written, no braces are inserted, a toast names the limit. |
| Untitled note, no workspace, drop an mp3, cancel Save As | Nothing is written under the process working directory. |
| `{{video assets/clip.mp4}}` with `width=640` | The player uses that width. Drag-resize writes the new size back into the source, and the line ending stays the file's ending. |
| `{{video https://youtube.com/watch?v=abc}}` | Still the YouTube player on the primary window, thumbnail elsewhere. |
| Note A embeds `assets/clip.mp4`. Note B contains `[[assets/clip.mp4]]`. | A's "Files in this note" lists the clip and lists B. B lists the clip and lists A. Clicking the other note opens it. |
| `photo.png` linked from a note, and a note named `photo` | The image's reverse list is the media list. The note's backlinks are the note list. They do not mix. |
| `{{video ../../outside.mp4}}` that resolves outside the note directory and the workspace | Card only. No WebView. The protocol does not serve that file. |
| File tree click on `clip.mp4` | No text tab of video bytes. The context item lists notes that link to it. |
| HTML export of a note with `{{audio assets/talk.mp3}}` | The HTML contains `<audio` and `assets/talk.mp3`, not a base64 payload. |
| Split view | Preview matches Rendered. The raw pane shows the source. |

## 7. Tests

Targeted. No new egui harness for pixels. No full `cargo test` as the only proof.

- Drop classification: `bmp`, `tiff`, `mp4`, `mp3`, `mkv`, `flac` take the media paths; `md` still opens as a document; an unknown extension is ignored.
- Copy refusal: a length above 512 MiB does not call the copy (pass the length in; do not allocate a 512 MiB buffer).
- Insert: a caret in the middle of `hello` produces a braced line that is its own paragraph, and one undo restores `hello`.
- Parser: `{{video assets/clip.mp4 width=640}}` is `VideoProvider::Local` with width 640. `{{audio assets/talk.mp3}}` is `AudioEmbed`. `{{video https://youtu.be/abc}}` is still YouTube. `see {{video assets/a.mp4}}` stays a paragraph. Round-trip keeps `source_text`.
- Sandbox: a resolved path inside the workspace is playable; a resolved path outside it is not; the custom-protocol handler returns no bytes for a path other than the one embed.
- Animation: a 2-frame GIF fixture returns two frames under the cap; a decoder asked for 33 frames stops at 32 or at frame 0. Use a tiny generated GIF in the test, not a binary checked in for its own sake.
- Index: note A `![](assets/photo.png)` and note B `[[assets/photo.png]]` share one media key, and `get_backlinks("photo")` does not return those entries. A `[[photo]]` note link still uses the stem map.
- Open: `FileType::from_extension("mp4")` is video, and the open path does not produce a document tab for that extension (unit-test the branch that decides external-or-media vs text).
- HTML: export of `{{audio assets/talk.mp3}}` contains the audio tag and the relative path.

Existing image-drop tests and `cargo test video_embed` still pass.

## 8. Suggested task split (for cyclopsctl)

One parent task per session.

1. **Still images** — `image` features, drop allowlist, `FileType`, MIME, a bmp/tiff decode test.
2. **GIF and WebP animation** — frame decode, caps, preview timer, single-frame stays on the old path.
3. **Drop and syntax** — copy, size cap, Save As, `{{video}}` / `{{audio}}` insert, `VideoProvider::Local`, `AudioEmbed`, parser tests. Rendered view may show the card for every local file at the end of this task.
4. **Playback** — sandbox, custom protocol, `<video>` / `<audio>` page, primary-window rule, resize for local video, card for the other extensions.
5. **Two-way index and panel** — media map, "Files in this note", file-tree item, wikilink click scrolls to the embed, video/audio never open as a text tab.
6. **Export and docs** — HTML tags, PDF filename text, `docs/technical/markdown/local-media.md`, the `docs/index.md` bullet.

Task 4 depends on task 3. Task 5 depends on task 3 (the syntax it indexes). Task 5 can run beside task 4. Task 6 is last.

## 9. Docs

When the code lands, add `docs/technical/markdown/local-media.md`: the extension lists, the 512 MiB cap, the copy location, the sandbox, the media key, and the fence-scanning note. Link it from `docs/index.md`. Update [video-embed-parsing.md](../../technical/markdown/video-embed-parsing.md) with one paragraph that local `{{video}}` is `VideoProvider::Local` and YouTube is unchanged. Leave [prd-local-graph.md](prd-local-graph.md) on notes only.

## 10. Risks (accepted or mitigated)

| Risk | Mitigation |
|------|------------|
| A large copy freezes the UI | 512 MiB cap. Under the cap, a hitch is accepted. No worker. |
| WebView audio/video codecs differ on Linux | Inline list is the common set. Anything else, and any WebView failure, is the Open card. |
| Child WebView focus steal | Reuse the YouTube focus and modal-hide rules. Do not invent a second overlay path. |
| Animated GIF memory | 32 frames and 16 MiB, then frame 0. |
| Media key collides with a note stem | Separate map. Extension kept. Tests in section 7. |
| `{{video ../secret}}` read by the protocol | Canonicalize, require the note directory or the workspace, serve only that one file. |
| Filename with spaces breaks the braced token | Whitespace in the copied stem becomes `-`. |
| comrak 1.0 later touches the paragraph pass | Local embeds are a post-pass, like YouTube. Re-check `{{video}}` / `{{audio}}` in the comrak bump. Do not do that bump in these tasks. |
