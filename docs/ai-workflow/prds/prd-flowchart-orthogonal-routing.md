# Ferrite — Flowchart orthogonal edge routing (PRD)

> **Status:** Ready for a cyclopsctl queue. Not started.
> **Version target:** v0.3.2 wave 2, the “Dense flowchart parity” row in [`docs/v0.3.2-plan.md`](../../v0.3.2-plan.md). Wave 1 does not wait on this.
> **Consumers:** Human review, then a cyclopsctl task queue.
> **Later work:** Drag-to-reposition with `%% @pos` write-back stays its own row in the v0.3.2 plan. This PRD does not move boxes. It makes the lines a pure function of the rectangles, so that later row can move a rectangle and call the same router.

## 1. Overview

Ferrite flowcharts attach arrows to the correct sides of the boxes. Between those sides the stroke is one straight segment whenever the segment misses every other box. On a fan-out that straight segment is a diagonal. Several diagonals leave one point, cross in the gap, and read as a scribble. mermaid.live draws the same graph as orthogonal polylines: a short run out of the box, a horizontal (or vertical) run in the gap, then a run into the next box. Corners are a small fillet, about 5 px.

The router that produces those polylines has to live in our Rust code. Ferrite does not call mermaid.js, elkjs, or any other diagram library. Placement stays the Sugiyama pass we already have, including `%% @pos` overrides. Routing is a second pass. Its only inputs are the final rectangles, the edges, the direction, and the subgraph frames. Moving a box later is a write to a rectangle followed by another call to that pass.

### Why this shape

| Choice | Decision |
|--------|----------|
| Who places boxes | Existing Sugiyama layout, then `apply_position_hints`. This PRD does not replace placement. |
| Who bends edges | A new in-tree router. One function of the **final** rectangles. |
| Search | Orthogonal grid (Hanan grid of the rectangle edges) plus A*. Diagonals are not candidates. |
| Why a bend costs extra | A bend penalty keeps an aligned column on one straight segment. The elbow exists because a diagonal is not on the grid. |
| Shared bus | Equal-cost bends snap to the centre of the open gap, so edges that cross the same gap share one line. |
| Stroke | Store the polyline. Paint a 5 px quadratic fillet. `linkStyle interpolate basis` stays an explicit smooth override. |
| Not used | elkjs, mermaid.js, ELK, libavoid, `graphlay`. `graphlay` 0.4 is pure Rust and has a `reroute(positions)` entry, and it still replaces placement and does not know our subgraphs, shapes, or `@pos`. The router stays ours. |

## 2. Goals

- A top-to-bottom edge whose boxes do not share an x leaves the source bottom, runs horizontally in the open gap, and enters the target top. Left-to-right, right-to-left, and bottom-to-top do the same on their flow axis.
- An edge whose ports already share the cross-axis coordinate is one straight segment along the flow.
- No routed segment passes through a rectangle that is not its own source or target, when any detour exists.
- Edges that cross the same open gap share that gap’s centre line, so a fan-out reads as one trunk splitting, and a fan-in as one trunk joining.
- `%% @pos` that moves one box leaves every other box where it was. The edges that touch the moved box are re-routed to its new rectangle. Edges that do not touch it change only if the shared-gap snap or a nudge requires it.
- Default corners are a 5 px fillet. Arrowheads follow the last segment. Labels sit on the longest segment.
- Existing flowchart fixtures (FC-83a, the coffee machine, the #165 dense graph, `@pos` coordinate tests) still pass.

## 3. Non-goals

- **Calling mermaid.js, elkjs, ELK, libavoid, Graphviz, or `graphlay`.** No new crate for layout or routing.
- **Replacing Sugiyama.** Node coordinates, rank assignment, crossing reduction, branch snap, and `resolve_layer_overlaps` stay. Dummy-node positions inside Sugiyama are not edge bend points.
- **Drag-to-reposition and `@pos` write-back.** No pointer handling, no source rewrite. The router must be callable again when a future task changes a rectangle.
- **Pixel-identical output to the current mermaid.live ELK layout.** Same structure: orthogonal runs in the gaps, fillet at the corners, boxes unmoved. ELK’s exact bend coordinates and its line hops are not the bar.
- **Line hops** (the small arc mermaid draws where two edges cross).
- **A new position syntax.** `%% @pos <id> <x> <y>` is the lock. This PRD consumes it. It does not extend it.
- **Changing `linkStyle` parsing.** `interpolate basis` still means “smooth this polyline”. It does not mean “draw a diagonal S-curve”.
- **Other diagram types.** Sequence, state, class, git graph, mindmap, ER, pie, gantt, journey, and timeline keep their current strokes.

## 4. Current state (verified in code, 2026-12-03)

### 4.1 Placement

`layout_flowchart` (`src/markdown/mermaid/flowchart/layout/mod.rs`) runs Sugiyama, computes subgraph bounds, then `apply_position_hints`. A hint overwrites `NodeLayout.pos` (top-left, layout pixels). `recompute_layout_bounds` grows `total_size`. Hinted ids are excluded from `resolve_layer_overlaps`. Subgraph frames are computed **before** the hint overwrite, so a hinted node can sit outside its frame. That frame bug stays out of scope here. Document it as still open.

`NodeLayout` is `pos` + `size` only. `FlowchartLayout` stores nodes, subgraphs, `total_size`, and `back_edges`. It does not store edge polylines.

### 4.2 Routing today

`route_forward_edge` (`flowchart/render/edges.rs`) returns the straight segment `(start, end)` when that segment misses every other node. Orthogonal waypoints (`try_orthogonal_route`: mid-gap bus, L-shape, side corridor) run only after a hit. That is why a clean fan-out stays diagonal.

Back-edges use a separate side-channel builder (`compute_back_edge_path`, lanes, inner-loop variants) tuned for FC-83a. Subgraph crossings insert their own waypoints (`compute_routed_path`) and then call the obstacle detour.

`compute_edge_endpoints` picks the flow-facing side (bottom/top for TD/BT, right/left for LR/RL), with a small sideways shift when the target is not downstream.

`linkStyle interpolate basis` runs `curve_straight_edge` → `basis_curve_segments` on a **single** diagonal, which is a cubic S, not a shared bus. Multi-segment routes already use Catmull-Rom. The S-curve exists because a straight segment has no corner to fillet (QA ISS-79).

Constants already in `flowchart/utils.rs`: `NODE_OBSTACLE_PADDING = 8`, `FORWARD_EDGE_LANE_SPACING = 10`, `BACK_EDGE_LOOP_MARGIN = 24`.

### 4.3 What already matches the later position feature

Edge drawing reads `NodeLayout` rectangles after hints (`docs/technical/mermaid/manual-layout.md`). Endpoints follow a moved box. The stroke does not become an elbow, and it does not consistently avoid the boxes the diagonal now crosses. The fix is to replace the stroke, not to add a second layout mode.

## 5. Functional requirements

### 5.1 One router, called after placement

**Behavior.**

- New module `src/markdown/mermaid/flowchart/route.rs`.
- Public-to-the-crate entry: given the final node rectangles, subgraph rectangles, edges, direction, and the back-edge set, return one polyline per flowchart edge. A polyline is `Vec<Pos2>`, source border first, target border last, at least two points.
- `layout_flowchart` calls it **after** `apply_position_hints` and `recompute_layout_bounds`. Store the polylines on `FlowchartLayout`, index-aligned with `Flowchart.edges`.
- Render reads the stored polyline. It does not invent a straight segment when a polyline is present.
- The function does not read Sugiyama layer indices. A caller that already has rectangles (a future drag) can call it without running Sugiyama.
- Deterministic: the same rectangles, edges, and direction always produce the same points. Quantize grid coordinates to whole pixels before building the grid so float noise cannot fork the path.

### 5.2 Orthogonal grid and search

**Behavior.**

- Build vertical lines at each rectangle’s left and right, expanded by `NODE_OBSTACLE_PADDING`, and at each port’s x. Build horizontal lines the same way from tops, bottoms, and port y’s. Vertices are intersections that lie outside every padded node rectangle. Connect neighbours on the same grid line when the open segment does not enter a padded node rectangle.
- Ports, top-to-bottom, when the target’s top is at or below the source’s bottom: source bottom-centre, target top-centre. Bottom-to-top, left-to-right, and right-to-left use the facing side in that direction. When the target is not on the downstream side of the source (a back-edge, or a box moved beside or upstream by `@pos`), the port is the side of each box that faces the other box. Back-edges also keep today’s outer-side preference (`back_edge_side_sign`): the source port is on that outer side, and the target port is the side facing that approach. The grid finds the path from those ports. Do not keep a second polyline builder for the steady state.
- Search with A*. Cost is Euclidean length of the orthogonal segment plus a bend penalty of **16 px** at each direction change. The penalty exists so a clear straight run beats a jog of equal span. It is not what creates elbows. Elbows exist because the grid has no diagonal edges.
- Among equal-cost paths, prefer the one whose off-axis bend lies closest to the centre of the open interval between the source exit and the target entry. For top-to-bottom that interval is `(source.bottom + padding, target.top - padding)` when that interval is non-empty.
- After every edge has a path, snap bends that cross the same open gap to one shared coordinate: the median of their chosen bend coordinates, quantized to a pixel. If the snapped segment would enter a padded rectangle, that edge keeps its own bend.
- Drop collinear points. A path that is axis-aligned end to end is exactly two points.
- Parallel edges with the same `(from, to)` are routed once, then offset into lanes of `FORWARD_EDGE_LANE_SPACING` (10 px), clamped so each port stays on its own box (the clamp `forward_lane_pixel_offset` already implements).
- If the search finds no path (the ports are sealed in by overlapping boxes), use the existing side-corridor fallback (`route_via_side_corridor` / `BACK_EDGE_LOOP_MARGIN`). Do not draw through a third box when a corridor exists. Do not panic.
- Self-loop (`from == to`): an orthogonal four-point bump on the side opposite the flow, outside the box by `BACK_EDGE_LOOP_MARGIN`. Do not send it through the grid.

### 5.3 Paint

**Behavior.**

- Default stroke walks the polyline. At each corner whose turn is not collinear, replace the corner with a quadratic fillet of radius **5 px**. The fillet’s cut length is `min(5 / sin(angle / 2), len1 / 2, len2 / 2)`, which is the contract in mermaid’s `generateRoundedPath`. A corner whose turn is within `1e-3` radians of 0 or π is drawn straight.
- Arrowheads use the direction of the last segment (and the first segment, reversed, when `arrow_start` is set). They sit at the polyline end, on the border.
- The label anchor is the midpoint of the longest segment. A two-point line keeps the midpoint of that single segment.
- `interpolate basis` does **not** call `basis_curve_segments` on these polylines. It samples the stored polyline with the existing Catmull-Rom helpers. The diagonal S-curve helper remains only for a path that is still a single non-axis-aligned segment (the side-corridor fallback, if that fallback is diagonal). An orthogonal polyline is never passed through `curve_straight_edge`.

### 5.4 Subgraph frames

**Behavior.**

- A subgraph rectangle is blocked on its border band and free in its interior.
- An edge with both ends inside a frame routes in that interior. The frame border is an obstacle for that edge.
- An edge with one end inside treats the border as an obstacle the path may cross once, at the grid point nearest the straight exit from the inner port. It does not travel along the title band. Reuse the current title-band clearance if the frame’s stored rect includes the title. Do not retune subgraph padding in this PRD.
- Edges that already have subgraph waypoint tests must not start cutting through member nodes. Where the grid path and the old `compute_routed_path` disagree, the grid path wins when it is clear of member nodes. If a grid path hits a member node and the old waypoints do not, keep the old waypoints for that edge and add a regression test that names the fixture.

### 5.5 What `@pos` already proves

**Behavior.**

- No new syntax. Hints still apply in `apply_position_hints` before routing.
- Routing sees the overridden rectangle. The polyline’s first point lies on the source border and the last point lies on the target border of those overridden rectangles.
- Unhinted nodes keep their Sugiyama coordinates. This PRD does not re-run placement after a hint.

## 6. Acceptance

Fixture, top to bottom, the architecture chart from the mermaid.live comparison:

```mermaid
flowchart TD
    A[AI agent or MCP client] --> B[MCP server]
    B --> C[Tool permissions and target checks]
    B --> D[Optional host services]
    C --> E[Desktop session]
    D --> F[Isolated browser]
    D --> G[Persistent tasks and session console]
    E --> H[Native mouse, keyboard and screen tools]
    E --> I[Accessibility controls]
    E --> J[App scripting]
    H --> K[Desktop applications]
    I --> K
    J --> K
```

| Case | Pass |
|------|------|
| `A --> B` when their centres share x | One vertical segment. |
| `B --> C` and `B --> D` | Each polyline is down, across, down. The two horizontal runs share a y. Neither segment intersects `A` or any later box. |
| `E --> H`, `E --> I`, `E --> J` | Same shared-gap rule. The long run to `J` stays in the gap under `E`. It does not pass through `F` or `G`. |
| `H --> K`, `I --> K`, `J --> K` | Shared gap above `K`. Three horizontals, one y. |
| Same fixture with `%% @pos J <x> <y>` placing `J` beside `E` | `E`, `H`, `I`, and `K` keep the coordinates they had without the hint. `E --> J` and `J --> K` end on `J`’s new border and do not cut through another box. |
| Same fixture, `flowchart LR` | The rules hold with the axes swapped. Aligned nodes are one horizontal segment. Fans share an x in the vertical gap. |
| FC-83a (`test_md/test_mermaid_issue_83.md`) | Back-edge strokes do not enter a third node’s rectangle. |
| #165 dense fixture | No node rectangles intersect. No forward segment enters a third node. |
| `linkStyle default interpolate basis` on the architecture fixture | The stroke is a smooth curve through the orthogonal waypoints. It is not the old single-diagonal S. |
| Coffee-machine chart at the top of `test_md/test_flowcharts.md` | Same-layer siblings still do not overlap. Edges still meet the boxes they name. |

Out of scope for the pass bar: matching mermaid.live’s ELK bend pixels, line hops, and subgraph frames that were already wrong because a hint moved a node after the frame was computed.

## 7. Tests

Targeted. No pixel golden files. No full `cargo test` as the deliverable of one edit.

- Router unit tests in `route.rs`, no egui: a two-node vertical chain returns two points. A one-parent two-child fan returns polylines whose horizontal y values are equal and whose segments miss the parent and both children. A child shifted with a rectangle override (the `@pos` case, constructed as rectangles, not through the parser) keeps the unshifted rectangles and reattaches the two incident polylines.
- `pos_hint_layout_tests` in `layout/mod.rs`: extend one test so a hinted node’s incident polyline endpoints lie on the hinted rectangle.
- Existing `obstacle_tests`, `fc_83a`, coffee-machine layout tests, and `test_layout_issue_165_dense_flowchart_no_overlap` still pass.
- A fillet test: three points that form a right angle produce a cut no longer than half of either segment, and a collinear triple produces no cut.
- `basis_curve_segments` is not used when the stored polyline has an axis-aligned bend. A small test can assert the draw path selects Catmull-Rom for `interpolate_basis` once the polyline has more than one segment. Do not require a painted frame.

## 8. Suggested task split (for cyclopsctl)

One parent task can be this PRD. Subtasks, each a session:

1. **Grid and search** — `route.rs`, ports, A*, bend penalty, collinear cleanup, side-corridor fallback, self-loop bump. Unit tests. Not wired to paint.
2. **Store and draw the polyline** — `FlowchartLayout` field, call after hints, `draw_edge` consumes it, straight-line early-out in `route_forward_edge` no longer used for forward edges. Architecture-fixture tests.
3. **Fillet, labels, arrowheads, basis** — 5 px quadratic fillet, longest-segment label, arrow tangent from the end segment, `interpolate basis` on the polyline only.
4. **Shared gap, lanes, back-edge ports** — median snap, parallel-lane offset, outer-side port for back-edges. FC-83a and #165 tests green.
5. **Subgraph frames on the grid** — interior free, border crossed once, fallback to old waypoints only when the grid path hits a member. Regression test named in the commit.

Docs land in the update phase of the last subtask (section 9).

## 9. Docs

When the code lands, add `docs/technical/mermaid/flowchart-orthogonal-routing.md` (router inputs, grid, bend penalty, shared-gap snap, fillet, what `@pos` does and does not do) and a single bullet in `docs/index.md`. Point the parity-matrix row “no edge bundling / orthogonal splines” at that note, and record that line hops and ELK pixel parity stay open. Do not claim drag-to-reposition shipped.

## 10. Risks (accepted or mitigated)

| Risk | Mitigation |
|------|------------|
| Replacing `compute_back_edge_path` regresses FC-83a | Outer-side port hint kept. Side corridor remains the no-path fallback. FC-83a is an acceptance row. |
| Shared-gap snap pulls a segment into a box | Snap is rejected per edge when the new segment hits a padded rectangle. |
| Subgraph grid path worse than today’s waypoints | Section 5.4 keeps the old waypoints for that edge and requires a named regression test. |
| Routing cost on large flowcharts | Flowcharts are small. Route once per layout, store the polyline, do not rebuild the grid per frame. No worker. |
| `basis_curve_segments` still drawing diagonals | Section 5.3: orthogonal polylines never enter `curve_straight_edge`. |
| Implementer pulls in `graphlay` or elkjs to save the search | Section 3. The search is in `route.rs`. |
