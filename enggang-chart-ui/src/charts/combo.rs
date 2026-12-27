//! Advanced Combo implementation: stacked/grouped bars, axes, labels, tooltip, legend.
use crate::interaction::{legend, tooltip};
use std::collections::HashMap;
use yew::prelude::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SeriesType {
    Bar,
    Line,
    Area,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum DataLabelMode {
    #[default]
    None,
    Individual,
    StackTotal,
    Both,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum CrosshairMode {
    None,
    #[default]
    X,
    XY,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ComboSeries {
    pub name: String,
    pub series_type: SeriesType,
    pub values: Vec<f64>,
    pub color: Option<String>,
    pub stack: Option<String>,
    pub y_axis_index: usize,
    pub smooth: bool,
    pub dashed: bool,
    pub visible: bool,
}
impl ComboSeries {
    pub fn bar(name: impl Into<String>, values: Vec<f64>) -> Self {
        Self {
            name: name.into(),
            series_type: SeriesType::Bar,
            values,
            color: None,
            stack: None,
            y_axis_index: 0,
            smooth: false,
            dashed: false,
            visible: true,
        }
    }
    pub fn line(name: impl Into<String>, values: Vec<f64>) -> Self {
        Self {
            name: name.into(),
            series_type: SeriesType::Line,
            values,
            color: None,
            stack: None,
            y_axis_index: 0,
            smooth: true,
            dashed: false,
            visible: true,
        }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct AxisOptions {
    pub name: String,
    pub unit: String,
    pub min: Option<f64>,
    pub max: Option<f64>,
}
impl Default for AxisOptions {
    fn default() -> Self {
        Self {
            name: String::new(),
            unit: String::new(),
            min: None,
            max: None,
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NumberFormat {
    Integer,
    Decimal(u8),
    Percent(u8),
    Compact,
}
impl Default for NumberFormat {
    fn default() -> Self {
        Self::Decimal(1)
    }
}
fn format_number(value: f64, mode: NumberFormat) -> String {
    if !value.is_finite() {
        return "-".into();
    }
    match mode {
        NumberFormat::Integer => format!("{value:.0}"),
        NumberFormat::Decimal(n) => format!("{:.*}", usize::from(n.min(6)), value),
        NumberFormat::Percent(n) => format!("{:.*}%", usize::from(n.min(6)), value),
        NumberFormat::Compact => {
            let a = value.abs();
            if a >= 1_000_000.0 {
                format!("{:.1}M", value / 1_000_000.0)
            } else if a >= 1_000.0 {
                format!("{:.1}K", value / 1_000.0)
            } else {
                format!("{value:.1}")
            }
        }
    }
}
fn axis_caption(axis: &AxisOptions) -> String {
    match (axis.name.is_empty(), axis.unit.is_empty()) {
        (true, true) => String::new(),
        (false, true) => axis.name.clone(),
        (true, false) => axis.unit.clone(),
        (false, false) => format!("{} ({})", axis.name, axis.unit),
    }
}
// Approximate SVG text collision test in viewBox coordinates.
fn reserve_label(
    placed: &mut Vec<(f64, f64, f64)>,
    x: f64,
    y: f64,
    text: &str,
    min_gap: f64,
) -> bool {
    let width = (text.chars().count() as f64 * 5.8).max(15.0);
    if placed
        .iter()
        .any(|(px, py, pw)| (x - px).abs() < (width + pw) / 2.0 + min_gap && (y - py).abs() < 13.0)
    {
        return false;
    }
    placed.push((x, y, width));
    true
}

fn clamp_window(start: usize, count: usize, total: usize, min_points: usize) -> (usize, usize) {
    if total == 0 {
        return (0, 0);
    }

    let minimum = min_points.max(1).min(total);
    let count = count.max(minimum).min(total);
    let start = start.min(total - count);

    (start, start + count)
}

fn zoom_window(
    start: usize,
    end: usize,
    total: usize,
    min_points: usize,
    zoom_in: bool,
) -> (usize, usize) {
    if total == 0 {
        return (0, 0);
    }
    let count = end.saturating_sub(start).max(1);
    let step = (count / 5).max(1);
    let new_count = if zoom_in {
        count.saturating_sub(step)
    } else {
        count.saturating_add(step)
    };
    let center = start + count / 2;
    let new_start = center.saturating_sub(new_count / 2);
    clamp_window(new_start, new_count, total, min_points)
}
#[derive(Clone, Debug, PartialEq)]
pub struct ComboOptions {
    pub left_axis: AxisOptions,
    pub right_axis: Option<AxisOptions>,
    pub show_grid: bool,
    pub show_legend: bool,
    pub show_data_labels: bool,
    pub smooth: bool,
    pub palette: Vec<String>,
    pub data_label_mode: DataLabelMode,
    pub left_number_format: NumberFormat,
    pub right_number_format: NumberFormat,
    pub smart_data_labels: bool,
    pub enable_zoom: bool,
    pub enable_pan: bool,
    pub min_visible_points: usize,
    pub x_axis_label_rotation: i32,
    pub crosshair_mode: CrosshairMode,
    pub show_floating_axis_labels: bool,
    pub highlight_active_points: bool,
    pub area_fill_opacity: f64,
}
impl Default for ComboOptions {
    fn default() -> Self {
        Self {
            left_axis: AxisOptions::default(),
            right_axis: None,
            show_grid: true,
            show_legend: true,
            show_data_labels: false,
            smooth: true,
            data_label_mode: DataLabelMode::None,
            left_number_format: NumberFormat::Decimal(1),
            right_number_format: NumberFormat::Decimal(1),
            smart_data_labels: true,
            palette: vec![
                "#428eff".into(),
                "#16bf99".into(),
                "#ff9b22".into(),
                "#a875ff".into(),
                "#ff647c".into(),
            ],
            enable_zoom: false,
            enable_pan: false,
            min_visible_points: 6,
            x_axis_label_rotation: 0,
            crosshair_mode: CrosshairMode::X,
            show_floating_axis_labels: false,
            highlight_active_points: false,
            area_fill_opacity: 0.16,
        }
    }
}
#[derive(Properties, Clone, PartialEq)]
pub struct AdvancedComboProps {
    pub title: String,
    pub labels: Vec<String>,
    pub series: Vec<ComboSeries>,
    #[prop_or_default]
    pub options: ComboOptions,
    #[prop_or(820.0)]
    pub width: f64,
    #[prop_or(360.0)]
    pub height: f64,
}

fn safe(v: f64) -> f64 {
    if v.is_finite() {
        v
    } else {
        0.0
    }
}
fn line_path(points: &[(f64, f64)], smooth: bool) -> String {
    if points.is_empty() {
        return String::new();
    }
    let mut d = format!("M {:.2} {:.2}", points[0].0, points[0].1);
    for i in 1..points.len() {
        let (x, y) = points[i];
        if smooth {
            let (px, py) = points[i - 1];
            let mid = (px + x) / 2.0;
            d.push_str(&format!(
                " C {:.2} {:.2} {:.2} {:.2} {:.2} {:.2}",
                mid, py, mid, y, x, y
            ));
        } else {
            d.push_str(&format!(" L {:.2} {:.2}", x, y));
        }
    }
    d
}
#[function_component(AdvancedComboChart)]
pub fn advanced_combo_chart(props: &AdvancedComboProps) -> Html {
    let hovered_index = use_state(|| None::<usize>);
    let hovered_y = use_state(|| None::<f64>);
    let hidden_series = use_state(std::collections::HashSet::<usize>::new);

    let total = props.labels.len();

    if total == 0 || props.series.is_empty() {
        return html! {
            <div class="eng-combo">
                <style>{crate::style::COMBO_CSS}</style>
                {"No data"}
            </div>
        };
    }

    let n = props.labels.len();
    if n == 0 || props.series.is_empty() {
        return html! {
        <div class="eng-combo">
            <style>{crate::style::COMBO_CSS}</style>
            {"No data"}
        </div>};
    }
    let w = props.width.max(360.0);
    let h = props.height.max(220.0);
    let left = 62.0;
    let right = w - if props.options.right_axis.is_some() {
        65.0
    } else {
        24.0
    };
    let top = 32.0;
    let rotation = props.options.x_axis_label_rotation.clamp(-90, 90);
    let bottom = h - if rotation == 0 { 48.0 } else { 95.0 };
    let pw = right - left;
    let ph = bottom - top;
    let active: Vec<(usize, &ComboSeries)> = props
        .series
        .iter()
        .enumerate()
        .filter(|(i, s)| s.visible && !hidden_series.contains(i))
        .collect();
    let mut keys: Vec<(usize, Option<String>, usize)> = Vec::new();
    for (j, s) in &active {
        if s.series_type == SeriesType::Bar {
            let key = (
                s.y_axis_index.min(1),
                s.stack.clone(),
                if s.stack.is_none() { *j } else { 0 },
            );
            if !keys.contains(&key) {
                keys.push(key);
            }
        }
    }

    let bar_groups = keys.len().max(1);
    let mut extents = [(0.0f64, 0.0f64), (0.0f64, 0.0f64)];
    let mut stack_values: HashMap<(usize, String, usize), (f64, f64)> = HashMap::new();
    for (j, s) in &active {
        let axis = s.y_axis_index.min(1);
        for i in 0..n {
            let v = safe(*s.values.get(i).unwrap_or(&0.0));
            if s.series_type == SeriesType::Bar {
                let (start, end) = if let Some(stack) = &s.stack {
                    let entry = stack_values.entry((axis, stack.clone(), i)).or_default();
                    if v >= 0.0 {
                        let start = entry.0;
                        entry.0 += v;
                        (start, entry.0)
                    } else {
                        let start = entry.1;
                        entry.1 += v;
                        (start, entry.1)
                    }
                } else {
                    (0.0, v)
                };
                extents[axis].0 = extents[axis].0.min(start).min(end);
                extents[axis].1 = extents[axis].1.max(start).max(end);
            } else {
                extents[axis].0 = extents[axis].0.min(v);
                extents[axis].1 = extents[axis].1.max(v);
            }
        }
        let _ = j;
    }
    let axes = [
        Some(&props.options.left_axis),
        props.options.right_axis.as_ref(),
    ];
    for axis in 0..2 {
        if let Some(opt) = axes[axis] {
            if let Some(min) = opt.min.filter(|v| v.is_finite()) {
                extents[axis].0 = min;
            }
            if let Some(max) = opt.max.filter(|v| v.is_finite()) {
                extents[axis].1 = max;
            }
        }
        if extents[axis].1 <= extents[axis].0 {
            extents[axis].1 = extents[axis].0 + 1.0;
        }
    }
    let x_at = |i: usize| left + (i as f64 + 0.5) * pw / n as f64;
    let y_at = |v: f64, axis: usize| {
        let (lo, hi) = extents[axis.min(1)];
        bottom - (v - lo) / (hi - lo) * ph
    };
    let mut elements: Vec<Html> = Vec::new();
    if props.options.show_grid {
        for i in 0..5 {
            let y = top + i as f64 * ph / 4.0;
            let v = extents[0].1 - (extents[0].1 - extents[0].0) * i as f64 / 4.0;
            elements.push(html!{
                <g>
                    <line x1={left.to_string()} x2={right.to_string()} y1={y.to_string()} y2={y.to_string()} stroke="#33445c" stroke-dasharray="3 5"/>
                    <text x="5" y={(y+4.0).to_string()} fill="#92a9c2" font-size="10">
                        {format_number(v, props.options.left_number_format)}
                        </text>
                </g>
            });
            if props.options.right_axis.is_some() {
                let rv = extents[1].1 - (extents[1].1 - extents[1].0) * i as f64 / 4.0;
                elements.push(html!{
                    <text x={(right+6.0).to_string()} y={(y+4.0).to_string()} fill="#92a9c2" font-size="10">
                        {format_number(rv, props.options.right_number_format)}
                    </text>});
            }
        }
    }
    let left_caption = axis_caption(&props.options.left_axis);
    if !left_caption.is_empty() {
        elements.push(html! {<text x={left.to_string()} y="17" fill="#92a9c2" font-size="11">{left_caption}</text>});
    }
    if let Some(axis) = &props.options.right_axis {
        let caption = axis_caption(axis);
        if !caption.is_empty() {
            elements.push(html! {<text x={right.to_string()} y="17" text-anchor="end" fill="#92a9c2" font-size="11">{caption}</text>});
        }
    }
    // Grouped and stacked bars. A shared stack occupies one slot, not one slot per series.
    let slot = pw / n as f64;
    let bw = (slot * 0.76 / bar_groups as f64).min(42.0);
    let label_mode = if props.options.data_label_mode != DataLabelMode::None {
        props.options.data_label_mode
    } else if props.options.show_data_labels {
        DataLabelMode::Individual
    } else {
        DataLabelMode::None
    };
    let show_individual = matches!(label_mode, DataLabelMode::Individual | DataLabelMode::Both);
    let show_stack_total = matches!(label_mode, DataLabelMode::StackTotal | DataLabelMode::Both);
    let mut label_positions: Vec<(f64, f64, f64)> = Vec::new();
    let mut cumulative: HashMap<(usize, String, usize), (f64, f64)> = HashMap::new();
    for (j, s) in &active {
        if s.series_type != SeriesType::Bar {
            continue;
        }
        let axis = s.y_axis_index.min(1);
        let group = if let Some(stack) = &s.stack {
            keys.iter()
                .position(|k| k.0 == axis && k.1.as_ref() == Some(stack))
                .unwrap_or(0)
        } else {
            keys.iter()
                .position(|k| k.0 == axis && k.1.is_none() && k.2 == *j)
                .unwrap_or(0)
        };
        let color = s
            .color
            .clone()
            .filter(|c| !c.is_empty())
            .unwrap_or_else(|| {
                props
                    .options
                    .palette
                    .get(*j % props.options.palette.len().max(1))
                    .cloned()
                    .unwrap_or_else(|| "#428eff".into())
            });
        for i in 0..n {
            let v = safe(*s.values.get(i).unwrap_or(&0.0));
            let (start, end) = if let Some(stack) = &s.stack {
                let entry = cumulative.entry((axis, stack.clone(), i)).or_default();
                if v >= 0.0 {
                    let a = entry.0;
                    entry.0 += v;
                    (a, entry.0)
                } else {
                    let a = entry.1;
                    entry.1 += v;
                    (a, entry.1)
                }
            } else {
                (0.0, v)
            };
            let x = x_at(i) - bar_groups as f64 * bw / 2.0 + group as f64 * bw;
            let y0 = y_at(start, axis);
            let y1 = y_at(end, axis);
            elements.push(html!{<rect class="bar" x={x.to_string()} y={y0.min(y1).to_string()} width={(bw-1.0).max(1.0).to_string()} height={(y1-y0).abs().max(0.5).to_string()} rx="2" fill={color.clone()}><title>{format!("{} | {}: {:.2}",props.labels[i],s.name,v)}</title></rect>});
            if show_individual && v.abs() > f64::EPSILON {
                let label_y = if v >= 0.0 {
                    y0.min(y1) - 4.0
                } else {
                    y0.max(y1) + 12.0
                };
                let label_x = x + bw / 2.0;
                let text = format_number(
                    v,
                    if axis == 1 {
                        props.options.right_number_format
                    } else {
                        props.options.left_number_format
                    },
                );
                if !props.options.smart_data_labels
                    || reserve_label(&mut label_positions, label_x, label_y, &text, 3.0)
                {
                    elements.push(html! {<text x={label_x.to_string()} y={label_y.to_string()}
                        text-anchor="middle" font-size="9" fill="#d9e9ff" pointer-events="none">{text}</text>});
                }
            }
        }
    }
    if show_stack_total {
        for (group_index, (axis, stack_name, _)) in keys.iter().enumerate() {
            let Some(stack_name) = stack_name else {
                continue;
            };
            for i in 0..n {
                let Some(&(positive, negative)) = cumulative.get(&(*axis, stack_name.clone(), i))
                else {
                    continue;
                };
                let total = positive + negative;
                if total.abs() <= f64::EPSILON {
                    continue;
                }
                let x = x_at(i) - bar_groups as f64 * bw / 2.0 + group_index as f64 * bw + bw / 2.0;
                let y = if total >= 0.0 {
                    y_at(positive, *axis) - 7.0
                } else {
                    y_at(negative, *axis) + 13.0
                };
                let text = format_number(
                    total,
                    if *axis == 1 {
                        props.options.right_number_format
                    } else {
                        props.options.left_number_format
                    },
                );
                // Suppress labels that overlap previously drawn labels.
                if !props.options.smart_data_labels
                    || reserve_label(&mut label_positions, x, y, &text, 3.0)
                {
                    elements.push(html! {<text x={x.to_string()} y={y.to_string()} text-anchor="middle"
                        font-size="10" font-weight="600" fill="#e8f1ff" pointer-events="none">{text}</text>});
                }
            }
        }
    }
    for (j, s) in &active {
        if s.series_type == SeriesType::Bar {
            continue;
        }
        let axis = s.y_axis_index.min(1);
        let color = s
            .color
            .clone()
            .filter(|c| !c.is_empty())
            .unwrap_or_else(|| {
                props
                    .options
                    .palette
                    .get(*j % props.options.palette.len().max(1))
                    .cloned()
                    .unwrap_or_else(|| "#16bf99".into())
            });
        let pts: Vec<(f64, f64)> = (0..n)
            .map(|i| (x_at(i), y_at(safe(*s.values.get(i).unwrap_or(&0.0)), axis)))
            .collect();
        let path = line_path(&pts, s.smooth && props.options.smooth);
        if s.series_type == SeriesType::Area {
            let fill = format!(
                "{path} L {:.2} {:.2} L {:.2} {:.2} Z",
                pts[n - 1].0,
                y_at(0.0, axis),
                pts[0].0,
                y_at(0.0, axis)
            );
            elements.push(html! {<path d={fill} fill={color.clone()} fill-opacity={props.options.area_fill_opacity.clamp(0.0, 1.0).to_string()}/>});
        }
        let dash = if s.dashed { "6 4" } else { "none" };
        elements.push(html!{
            <path class="trend" d={path} fill="none" stroke={color.clone()} stroke-width="2.6" stroke-linecap="round" stroke-dasharray={dash}/>
        });
        for (i, (x, y)) in pts.iter().enumerate() {
            elements.push(html!{
                <circle cx={x.to_string()} cy={y.to_string()} r="3" fill={color.clone()}>
                    <title>
                        {format!("{} | {}: {:.2}",props.labels[i],s.name,s.values.get(i).unwrap_or(&0.0))}
                    </title>
                </circle>
            });
        }
    }
    let labels = props
        .labels
        .iter()
        .enumerate()
        .filter(|(i, _)| *i % (n / 10).max(1) == 0)
        .map(|(i, label)| {
            let xx = x_at(i);
            let yy = if rotation == 0 {
                h - 20.0
            } else {
                bottom + 10.0
            };
            let anchor = if rotation == 0 {
                "middle"
            } else if rotation > 0 {
                "start"
            } else {
                "end"
            };
            let transform = format!("rotate({rotation} {xx} {yy})");
            html! { <text x={xx.to_string()} y={yy.to_string()} transform={transform}
            text-anchor={anchor} font-size="10" fill="#91a9c2">{label.clone()}</text> }
        });
    let hover_zones: Vec<Html> = (0..n)
        .map(|i| {
            let hovered_index = hovered_index.clone();
            let hovered_y = hovered_y.clone();
            let x = left + i as f64 * slot;
            // Each transparent zone receives mouse coordinates in CSS pixels.
            // Normalise Y using the zone's DOM height via offset_y only when available.
            html! { <rect x={x.to_string()} y={top.to_string()}
                width={slot.to_string()} height={ph.to_string()} fill="transparent"
                onmouseenter={Callback::from(move |_| hovered_index.set(Some(i)))}
                onmousemove={Callback::from(move |e: MouseEvent| {
                    let y = (top + e.offset_y() as f64).clamp(top, bottom);
                    hovered_y.set(Some(y));
                })}/>
            }
        })
        .collect();
    let tooltip: Html = if let Some(index) = *hovered_index {
        let label = props.labels.get(index).cloned().unwrap_or_default();
        let left_percent = (x_at(index) / w * 100.0).clamp(5.0, 65.0);

        html! {
            <div
                class="eng-combo-tooltip"
                style={format!("left: {left_percent:.2}%;")}
            >
                <div class="eng-combo-tooltip-title">
                    {label}
                </div>

                {
                    for active.iter().map(|(series_index, series)| {
                        let value = series.values
                            .get(index)
                            .copied()
                            .unwrap_or(0.0);

                        let color = series.color
                            .clone()
                            .filter(|c| !c.is_empty())
                            .or_else(|| {
                                props.options.palette
                                    .get(
                                        *series_index
                                            % props.options.palette.len().max(1)
                                    )
                                    .cloned()
                            })
                            .unwrap_or_else(|| "#428eff".into());

                        html! {
                            <div class="eng-combo-tooltip-row">
                                <span class="eng-combo-tooltip-name">
                                    <span
                                        class="eng-combo-tooltip-dot"
                                        style={format!("background: {color};")}
                                    />
                                    {series.name.clone()}
                                </span>

                                <span class="eng-combo-tooltip-value">
                                    {format_number(value, if series.y_axis_index==1 {props.options.right_number_format} else {props.options.left_number_format})}
                                </span>
                            </div>
                        }
                    })
                }
            </div>
        }
    } else {
        Html::default()
    };

    let crosshair: Html = if let Some(index) = *hovered_index {
        if props.options.crosshair_mode == CrosshairMode::None {
            Html::default()
        } else {
            let x = x_at(index);
            let y = (*hovered_y)
                .unwrap_or((top + bottom) / 2.0)
                .clamp(top, bottom);
            let xy = props.options.crosshair_mode == CrosshairMode::XY;
            let label = props.labels.get(index).cloned().unwrap_or_default();
            let active_markers: Vec<Html> = if props.options.highlight_active_points {
                active
                    .iter()
                    .filter(|(_, s)| s.series_type != SeriesType::Bar)
                    .map(|(j, s)| {
                        let axis = s.y_axis_index.min(1);
                        let cy = y_at(safe(*s.values.get(index).unwrap_or(&0.0)), axis);
                        let color = s
                            .color
                            .clone()
                            .filter(|c| !c.is_empty())
                            .or_else(|| {
                                props
                                    .options
                                    .palette
                                    .get(*j % props.options.palette.len().max(1))
                                    .cloned()
                            })
                            .unwrap_or_else(|| "#428eff".into());
                        html! {<circle cx={x.to_string()} cy={cy.to_string()} r="6"
                        fill={color} stroke="#f8fafc" stroke-width="1.5" pointer-events="none"/>}
                    })
                    .collect()
            } else {
                Vec::new()
            };
            let axis_labels = if xy && props.options.show_floating_axis_labels {
                let left_value = extents[0].0 + (bottom - y) / ph * (extents[0].1 - extents[0].0);
                let left_text = format_number(left_value, props.options.left_number_format);
                let right_label = if props.options.right_axis.is_some() {
                    let value = extents[1].0 + (bottom - y) / ph * (extents[1].1 - extents[1].0);
                    html! {<g pointer-events="none">
                        <rect x={(right+2.0).to_string()} y={(y-9.0).to_string()} width={(w-right-3.0).to_string()} height="18" rx="3" fill="#34466e"/>
                        <text x={(w-4.0).to_string()} y={(y+3.0).to_string()} text-anchor="end" font-size="10" fill="white">{format_number(value,props.options.right_number_format)}</text>
                    </g>}
                } else {
                    Html::default()
                };
                html! {<g pointer-events="none">
                    <rect x="1" y={(y-9.0).to_string()} width={(left-4.0).to_string()} height="18" rx="3" fill="#34466e"/>
                    <text x={(left-7.0).to_string()} y={(y+3.0).to_string()} text-anchor="end" font-size="10" fill="white">{left_text}</text>
                    {right_label}
                </g>}
            } else {
                Html::default()
            };
            html! {<g pointer-events="none">
                {tooltip::crosshair(x,top,bottom)}
                {if xy { html! {<line x1={left.to_string()} x2={right.to_string()}
                    y1={y.to_string()} y2={y.to_string()} stroke="#94a3b8" stroke-width="1" stroke-dasharray="3 3"/>} } else {Html::default()}}
                <rect x={(x-25.0).clamp(0.0,w-50.0).to_string()} y={(bottom+3.0).to_string()} width="50" height="18" rx="3" fill="#34466e"/>
                <text x={x.to_string()} y={(bottom+15.0).to_string()} text-anchor="middle" font-size="10" fill="white">{label}</text>
                {axis_labels}{for active_markers}
            </g>}
        }
    } else {
        Html::default()
    };
    let on_mouse_leave = {
        let hovered_index = hovered_index.clone();

        Callback::from(move |_: MouseEvent| {
            hovered_index.set(None);
        })
    };

    let legend: Html = if props.options.show_legend {
        html! {
            <div class="eng-combo-legend" aria-label="Toggle chart series">
                {for props.series.iter().enumerate().map(|(i,s)| {
                    let color=s.color.clone().filter(|c|!c.is_empty())
                        .or_else(||props.options.palette.get(i%props.options.palette.len().max(1)).cloned())
                        .unwrap_or_else(||"#428eff".to_string());
                    let enabled=s.visible && !hidden_series.contains(&i);
                    let hidden_series=hidden_series.clone();
                    let hovered_index=hovered_index.clone();
                    let onclick=Callback::from(move |_| {
                        let next=legend::toggle(&*hidden_series,i);
                        hidden_series.set(next);
                        hovered_index.set(None);
                    });
                    html! {
                        <button type="button" class="eng-combo-legend-button"
                            disabled={!s.visible} aria-pressed={enabled.to_string()} {onclick}>
                            <i style={format!("background:{color}")}></i>
                            {s.name.clone()}
                        </button>
                    }
                })}
            </div>
        }
    } else {
        Html::default()
    };

    html! {
        <div class="eng-combo">
            <style>{crate::style::COMBO_CSS}</style>
            <h3>{props.title.clone()}</h3>
            <svg
                viewBox={format!("0 0 {} {}", w, h)}
                role="img"
                aria-label={props.title.clone()}
                onmouseleave={on_mouse_leave}
            >
                {for elements}
                {crosshair}
                {for labels}
                {for hover_zones}
            </svg>
            {tooltip}
            {legend}
        </div>
    }
}
