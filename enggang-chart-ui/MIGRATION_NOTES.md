# Single integrated library

One modular ChartData / ChartType model and one standard SVG renderer. Advanced Combo remains its dedicated chart engine, dispatched through ChartType::Combo; ZoomComboChart is preserved.

Original builder names are adapters to modular Chart, advanced Combo, specialized Waterfall, and Scatter Regression. No legacy_svg renderer or duplicate ChartData model.

Known parity gaps: `build_vertical_bar_chart_pct` retains percentage display behavior only through fixed 0..100 bounds; regression axis names are not drawn; dashed line style is approximated by disabling smoothing in the builder adapter. No guarantee of full original builder styling parity.

Cargo is not available here; run cargo check and browser regression tests before replacing a working version.
