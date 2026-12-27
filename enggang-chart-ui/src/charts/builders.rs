//! Compatibility builders mapped to the modular model, without duplicate renderer.
pub use crate::charts::waterfall::{
    WaterfallInput as WaterfallData, WaterfallItem as WaterfallStep,
};
use crate::charts::{
    combo_engine::{ComboOptions, ComboSeries},
    scatter::ScatterParams,
    waterfall::WaterfallInput,
    zoom_combo::ZoomComboChart,
};
use crate::{Chart, ChartData, ChartSeries, ChartTheme, ChartType};
use yew::prelude::*;
#[derive(Clone, Debug, PartialEq)]
pub struct ComboBarSeries {
    pub name: String,
    pub color: String,
    pub values: Vec<f64>,
    pub stack: Option<String>,
}
#[derive(Clone, Debug, PartialEq)]
pub struct ComboLineSeries {
    pub name: String,
    pub color: String,
    pub values: Vec<f64>,
    pub y_axis_index: usize,
    pub dashed: bool,
}
#[derive(Clone, Debug, PartialEq)]
pub enum ChartDefinition {
    Standard {
        kind: ChartType,
        data: ChartData,
        theme: ChartTheme,
        percent: bool,
    },
    Combo {
        labels: Vec<String>,
        bars: Vec<ComboBarSeries>,
        lines: Vec<ComboLineSeries>,
        left_axis_name: String,
        right_axis_name: Option<String>,
        rotation: i32,
        theme: ChartTheme,
    },
    Waterfall {
        data: WaterfallInput,
        title: String,
        theme: ChartTheme,
    },
    ScatterRegression {
        params: ScatterParams,
        theme: ChartTheme,
    },
}
fn single(
    kind: ChartType,
    labels: &[String],
    values: &[f64],
    color: &str,
    theme: &ChartTheme,
    percent: bool,
) -> ChartDefinition {
    ChartDefinition::Standard {
        kind,
        data: ChartData::new(
            labels.to_vec(),
            vec![ChartSeries::new("Value", values.to_vec(), color)],
        ),
        theme: theme.clone(),
        percent,
    }
}
pub fn build_line_chart(
    labels: &[String],
    values: &[f64],
    color: &str,
    _axis: &str,
    theme: &ChartTheme,
) -> ChartDefinition {
    single(ChartType::Line, labels, values, color, theme, false)
}
pub fn build_area_chart(
    labels: &[String],
    values: &[f64],
    color: &str,
    _axis: &str,
    theme: &ChartTheme,
) -> ChartDefinition {
    single(ChartType::Area, labels, values, color, theme, false)
}
pub fn build_horizontal_bar_chart(
    labels: &[String],
    values: &[f64],
    color: &str,
    theme: &ChartTheme,
) -> ChartDefinition {
    single(ChartType::Bar, labels, values, color, theme, false)
}
pub fn build_vertical_bar_chart(
    labels: &[String],
    values: &[f64],
    color: &str,
    theme: &ChartTheme,
) -> ChartDefinition {
    single(ChartType::Column, labels, values, color, theme, false)
}
pub fn build_vertical_bar_chart_pct(
    labels: &[String],
    values: &[f64],
    color: &str,
    theme: &ChartTheme,
) -> ChartDefinition {
    single(ChartType::Column, labels, values, color, theme, true)
}
pub fn build_stacked_bar_chart(
    labels: &[String],
    datasets: &[(String, Vec<f64>, String)],
    theme: &ChartTheme,
    _time_bin_minutes: u32,
) -> ChartDefinition {
    ChartDefinition::Standard {
        kind: ChartType::StackedColumn,
        data: ChartData::new(
            labels.to_vec(),
            datasets
                .iter()
                .map(|(n, v, c)| ChartSeries::new(n, v.clone(), c))
                .collect(),
        ),
        theme: theme.clone(),
        percent: false,
    }
}
pub fn build_combo_chart(
    labels: &[String],
    bars: Vec<ComboBarSeries>,
    lines: Vec<ComboLineSeries>,
    left_axis_name: &str,
    right_axis_name: Option<&str>,
    theme: &ChartTheme,
    rotate: i32,
) -> ChartDefinition {
    ChartDefinition::Combo {
        labels: labels.to_vec(),
        bars,
        lines,
        left_axis_name: left_axis_name.into(),
        right_axis_name: right_axis_name.map(str::to_owned),
        rotation: rotate,
        theme: theme.clone(),
    }
}
pub fn build_waterfall_chart(
    data: &WaterfallInput,
    title: &str,
    theme: &ChartTheme,
) -> ChartDefinition {
    ChartDefinition::Waterfall {
        data: data.clone(),
        title: title.into(),
        theme: theme.clone(),
    }
}
pub fn build_scatter_with_regression(params: ScatterParams, theme: &ChartTheme) -> ChartDefinition {
    ChartDefinition::ScatterRegression {
        params,
        theme: theme.clone(),
    }
}
#[derive(Properties, Clone, PartialEq)]
pub struct DashboardChartProps {
    pub definition: ChartDefinition,
    #[prop_or(720.0)]
    pub width: f64,
    #[prop_or(340.0)]
    pub height: f64,
}
#[function_component(DashboardChart)]
pub fn dashboard_chart(props: &DashboardChartProps) -> Html {
    match &props.definition {
        ChartDefinition::Standard {
            kind,
            data,
            theme,
            percent,
        } => {
            let mut options = crate::ChartOptions::default();
            if *percent {
                options.y_min = Some(0.0);
                options.y_max = Some(100.0);
            }
            html! {<Chart kind={*kind} data={data.clone()} theme={theme.clone()} options={options} width={props.width} height={props.height}/>}
        }
        ChartDefinition::Combo {
            labels,
            bars,
            lines,
            left_axis_name,
            right_axis_name,
            rotation,
            theme: _,
        } => {
            let mut series: Vec<ComboSeries> = bars
                .iter()
                .map(|b| {
                    let mut s = ComboSeries::bar(&b.name, b.values.clone());
                    s.color = Some(b.color.clone());
                    s.stack = b.stack.clone();
                    s
                })
                .collect();
            series.extend(lines.iter().map(|l| {
                let mut s = ComboSeries::line(&l.name, l.values.clone());
                s.color = Some(l.color.clone());
                s.y_axis_index = l.y_axis_index;
                s.dashed = l.dashed;
                s
            }));
            let mut options = ComboOptions::default();
            options.left_axis.name = left_axis_name.clone();
            options.x_axis_label_rotation = *rotation;
            if let Some(name) = right_axis_name {
                options.right_axis = Some(crate::charts::combo_engine::AxisOptions {
                    name: name.clone(),
                    ..Default::default()
                });
            }
            html! {<ZoomComboChart title={String::new()} labels={labels.clone()} series={series} options={options} width={props.width} height={props.height}/>}
        }
        ChartDefinition::Waterfall { data, title, theme } => {
            crate::charts::waterfall::render(data, title, theme, props.width, props.height)
        }
        ChartDefinition::ScatterRegression { params, theme } => {
            crate::charts::scatter::render_regression(params, theme, props.width, props.height)
        }
    }
}
