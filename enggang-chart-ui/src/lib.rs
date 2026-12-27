//! Reusable SVG chart components for Rust/Yew. CSS embedded in Rust.
pub mod charts;
pub mod components;
pub mod core;
pub mod data;
pub mod interaction;
pub mod options;
pub mod renderer;
pub mod style;
pub use components::chart::{Chart, ChartProps};
pub use data::series::{ChartData, ChartSeries, ChartType};
pub use options::chart_options::ChartOptions;
pub use options::chart_theme::ChartTheme;

// Advanced combo engine and zoom/pan are integrated without a second SVG renderer.
pub use charts::builders::{
    build_area_chart, build_combo_chart, build_horizontal_bar_chart, build_line_chart,
    build_scatter_with_regression, build_stacked_bar_chart, build_vertical_bar_chart,
    build_vertical_bar_chart_pct, build_waterfall_chart, ChartDefinition, ComboBarSeries,
    ComboLineSeries, DashboardChart,
};
pub use charts::combo_engine::{
    AdvancedComboChart, AdvancedComboProps, AxisOptions, ComboOptions, ComboSeries, DataLabelMode,
    NumberFormat, SeriesType,
};
pub use charts::gantt::{GanttChart, GanttStatus, GanttTask};
pub use charts::histogram::HistogramChart;
pub use charts::pareto::{ParetoChart, ParetoItem};
pub use charts::radar::{RadarChart, RadarChartProps, RadarSeries};
pub use charts::radial_progress::{RadialProgressChart, RadialProgressItem, RadialProgressProps};
pub use charts::sankey::{SankeyChart, SankeyFlow};
pub use charts::scatter::ScatterParams;
pub use charts::waterfall::{WaterfallInput, WaterfallItem};
pub use charts::zoom_combo::{ZoomComboChart, ZoomComboProps};
pub use components::chart_viewport::{ChartViewport, ChartViewportOptions};
