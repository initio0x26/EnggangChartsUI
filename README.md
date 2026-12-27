# Enggang Chart UI: modular Rust/Yew/SVG library

One ChartData and ChartType model. Standard chart geometry lives in charts/line, area, column, bar, circular. Scatter regression and Waterfall have dedicated modules. Advanced Combo is implemented in charts/combo.rs; zoom/pan wrapper is in interaction/zoom.rs. Legacy module paths combo_engine and zoom_combo only re-export the canonical implementation.

CSS is embedded in Rust (`src/style.rs`). No ECharts/Charming or Tailwind required.

## Run demo

```sh
cd demo
rustup target add wasm32-unknown-unknown
trunk serve
```

## Build checks

```sh
cd enggang-chart-ui
cargo check
cargo test
cargo check --target wasm32-unknown-unknown
```

## Standard API

`<Chart kind={ChartType::Line} data={data} title={"Production".to_string()} />`

For advanced Combo, set `combo_series` and `combo_options` on `<Chart kind={ChartType::Combo} ... />`, or use `ZoomComboChart` directly. For Waterfall and Scatter, use `waterfall_data` or `scatter_params` respectively, or the existing builder adapters.

## Validation

Source is complete for the chart types included in the demo. Compilation and browser regression have not been run in this authoring environment (Cargo unavailable). Before replacing a working build, run the checks above.
