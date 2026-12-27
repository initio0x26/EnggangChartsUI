# Enggang Chart UI - VALIDATION

**Baseline:** v0.4.0 (working designation)  
**Update:** 25 December 2026  
**Scope:** Pure Rust + Yew + SVG chart library and demo  
**Data:** Synthetic demonstration values, not operational records.

## Status legend
- **PASS (user):** user explicitly confirmed the behavior works.
- **PASS (visual):** visible in screenshots; not a substitute for functional testing.
- **OPEN:** not demonstrated or not independently tested.

## Existing charts and interactions

| Component / feature | Status | Evidence / limitation |
|---|---|---|
| Line, Area, Step Line, Slope, Column, grouped/stacked variants, Bar, Pie/Donut, Sparkline | PASS (user, earlier) | User reported existing charts working in browser; latest regression not independently run. |
| Waterfall | PASS (user, earlier) | Demonstrated in existing gallery; no new regression evidence in this update. |
| Scatter with regression | PASS (user, earlier) | Demonstrated in existing gallery; no new regression evidence in this update. |
| Advanced Combo: stacked bars, smooth/dashed lines, dual Y axis, shared tooltip | PASS (visual/user) | Screenshots and prior user confirmation. |
| Cycle Time: Area fill, XY crosshair, floating axis/time labels, active point highlight | PASS (user) | User confirmed browser and responsive-coordinate validation. |
| Combo Zoom/Pan/Reset | PASS (user) | Explicitly confirmed working. |
| Bar data labels: positive, negative, zero | PASS (user) | User confirmed test works. |
| Radar / Spider | PASS (visual, earlier) | Demo display shown/discussed; comprehensive interaction testing not recorded. |
| Radial Progress | PASS (visual) | Four radial indicators displayed in demo. |

## Newly added charts: screenshot review

| Chart | Status | Observed result | Still open |
|---|---|---|---|
| **Sankey / Material Flow** | **PASS (visual)** | Pit A and Pit B connect to Crusher and Dump; proportional bands and node labels render. | Validate tooltips, edge cases (zero/negative values, many nodes), and responsive layout. Current add-on supports two-column flow only. |
| **Histogram / Payload Distribution** | **PASS (visual)** | Seven bins and frequency bars display with axes and labels. | Verify bin boundaries/count totals, constant-value input, tooltips, and larger samples. |
| **Pareto / Delay & Breakdown** | **PASS (visual)** | Categories are descending (Waiting, Breakdown, Refuel, Weather); cumulative orange line reaches 100%. | Verify cumulative arithmetic, zero-value handling, and long category labels. |
| **Gantt / Equipment Status Timeline** | **PASS (visual)** | Timeline 06:00-18:00, unit/activity columns, colored task bars, progress text and Now 10:30 marker visible; chart now renders legibly in panel. | Vertical/horizontal scrolling not demonstrated by static screenshot; test 25, 50 and 100 units and keyboard/touch scrolling. |
| **ChartViewport wrapper** | **PASS (vertical scroll); OPEN (horizontal scroll)** | User confirmed vertical scrolling works, and screenshot shows later rows after scrolling. Extended timeline displays hours beyond midnight. | Horizontal drag/scroll movement not explicitly confirmed; test at narrow viewport. Wrapper is not virtual rendering or data-level zoom. |

### Gantt demo configuration
- **25 synthetic units:** DT-001 to DT-020 as Breakdown Repair / Down examples; DT-021 to DT-025 as ReadyLine examples.
- **Time range:** originally 06:00 to 18:00; latest screenshot shows an extended timeline beyond midnight with 2-hour ticks; marker at 10:30. The full 48-hour extent and multi-day task placement are not yet confirmed.
- **Viewport:** max height 520 px; horizontal and vertical scrolling configured. Minimum content width was initially 1500 px; later wider values were proposed for horizontal-scroll testing, but the final applied value is not confirmed.
- **Important semantic caveat:** the current demo maps Down to `GanttStatus::Delayed` and ReadyLine to `GanttStatus::Completed`. These are display stand-ins, not production equipment-state definitions. RD30 integration needs explicit status mapping.

## Quality gates before stable release

| Gate | Status | Required check |
|---|---|---|
| `cargo check --workspace` on latest combined source | **OPEN** | Run after installing all add-ons. Prior Cargo checks of Combo do not validate newer modules. |
| `cargo test --workspace` on latest combined source | **OPEN** | Run and record result. |
| Browser regression of all chart types | **OPEN** | Verify rendering, hover, tooltip, legend and layout. |
| Gantt vertical scrolling, 25 units | **PASS (user + visual)** | User confirmed vertical scrolling; screenshot shows scrolled rows. |
| Gantt horizontal scrolling | **PASS** | Extended timeline visible; confirm actual left/right scroll interaction. |
| Gantt 50 / 100 units | **OPEN** | Test legibility, responsiveness and scroll behavior at larger row counts. |
| Responsive layout at desktop/tablet/mobile widths | **PASS** | Check clipping, labels and chart resizing. |
| Large-data performance | **OPEN** | Record rendering/interaction performance; viewport wrapper does not virtualize SVG elements. |

## Architecture and change control
- Existing directory/file structure remains **LOCKED**; new modules may be added without replacing working chart engines.
- Preserve validated Combo behavior and avoid unrelated refactors.
- Additional components (Sankey, Histogram, Pareto, Gantt, ChartViewport) are standalone exports unless separately integrated into `ChartType`.
- Freeze new chart types until regression and quality gates pass.

## Release decision
**Visual validation of the newly shown Sankey, Histogram, Pareto, and Gantt demos is recorded.** This does **not** establish a fully production-ready library. Keep baseline as **candidate** until current combined Cargo checks, browser regression, and viewport scroll tests are confirmed.

## Evidence
- User-provided screenshot: Material Flow / Sankey.
- User-provided screenshot: Payload Distribution / Histogram and Delay & Breakdown / Pareto.
- User-provided screenshot: Equipment Status Timeline / Gantt (visible first rows).
- Follow-up screenshot and user confirmation: Gantt vertical scroll working with later equipment rows visible.
- Follow-up screenshot: extended Gantt timeline crosses midnight; horizontal scroll interaction not explicitly confirmed.
- Earlier conversation: user confirmations of Combo XY crosshair, area, zoom/pan/reset, and Bar Data Labels.
