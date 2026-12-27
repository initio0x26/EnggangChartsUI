//! Radar / spider chart using Yew and SVG. Values are normalized by max_value.
use std::f64::consts::PI;
use yew::prelude::*;

#[derive(Clone, Debug, PartialEq)]
pub struct RadarSeries {
    pub name: String,
    pub values: Vec<f64>,
    pub color: String,
}
impl RadarSeries {
    pub fn new(name: impl Into<String>, values: Vec<f64>, color: impl Into<String>) -> Self {
        Self { name: name.into(), values, color: color.into() }
    }
}

#[derive(Properties, Clone, PartialEq)]
pub struct RadarChartProps {
    pub axes: Vec<String>,
    pub series: Vec<RadarSeries>,
    #[prop_or(100.0)] pub max_value: f64,
    #[prop_or(520.0)] pub width: f64,
    #[prop_or(390.0)] pub height: f64,
    #[prop_or(5)] pub rings: usize,
    #[prop_or(0.20)] pub fill_opacity: f64,
}

#[function_component(RadarChart)]
pub fn radar_chart(props: &RadarChartProps) -> Html {
    let n = props.axes.len();
    if n < 3 || props.series.is_empty() {
        return html! {<div class="eng-radar-empty">{"Radar needs at least 3 axes and one series"}</div>};
    }
    let w = if props.width.is_finite() {props.width.max(300.0)} else {520.0};
    let h = if props.height.is_finite() {props.height.max(260.0)} else {390.0};
    let max = if props.max_value.is_finite() && props.max_value > 0.0 {props.max_value} else {100.0};
    let cx = w / 2.0;
    let cy = (h - 35.0) / 2.0;
    let radius = ((w - 130.0) / 2.0).min((h - 105.0) / 2.0).max(30.0);
    let point = |i: usize, fraction: f64| {
        let angle = -PI / 2.0 + i as f64 * 2.0 * PI / n as f64;
        (cx + radius * fraction * angle.cos(), cy + radius * fraction * angle.sin())
    };
    let polygon = |fraction: f64| -> String {
        (0..n).map(|i| {let (x,y)=point(i,fraction);format!("{x:.2},{y:.2}")}).collect::<Vec<_>>().join(" ")
    };
    let rings = props.rings.clamp(1, 10);
    let opacity = if props.fill_opacity.is_finite() {props.fill_opacity.clamp(0.0,1.0)} else {0.2};
    html! {<div class="eng-radar" style="width:100%;min-width:0;color:#eaf1ff;font-family:system-ui,sans-serif;">
        <svg viewBox={format!("0 0 {w} {h}")} style="width:100%;height:auto;display:block;" role="img" aria-label="Radar chart">
            {for (1..=rings).map(|r| html! {<polygon points={polygon(r as f64/rings as f64)} fill="none" stroke="#3b5069" stroke-width="1"/>})}
            {for (0..n).map(|i| {let (x,y)=point(i,1.0);html! {<line x1={cx.to_string()} y1={cy.to_string()} x2={x.to_string()} y2={y.to_string()} stroke="#3b5069"/>}})}
            {for props.series.iter().map(|s| {
                let color = if s.color.trim().is_empty() {"#438fff"} else {s.color.as_str()};
                let pts = (0..n).map(|i| {
                    let value = s.values.get(i).copied().unwrap_or(0.0);
                    let fraction = if value.is_finite() {(value/max).clamp(0.0,1.0)} else {0.0};
                    point(i,fraction)
                }).collect::<Vec<_>>();
                let coords = pts.iter().map(|(x,y)|format!("{x:.2},{y:.2}")).collect::<Vec<_>>().join(" ");
                html! {<g>
                    <polygon points={coords} fill={color.to_string()} fill-opacity={opacity.to_string()} stroke={color.to_string()} stroke-width="2.5"/>
                    {for pts.iter().enumerate().map(|(i,(x,y))|html! {<circle cx={x.to_string()} cy={y.to_string()} r="3.5" fill={color.to_string()}>
                        <title>{format!("{} / {}: {:.1}",s.name,props.axes[i],s.values.get(i).copied().unwrap_or(0.0))}</title>
                    </circle>})}
                </g>}
            })}
            {for props.axes.iter().enumerate().map(|(i,label)| {
                let (x,y)=point(i,1.17);
                html! {<text x={x.to_string()} y={y.to_string()} text-anchor="middle" dominant-baseline="middle" fill="#c5d7ee" font-size="11">{label.clone()}</text>}
            })}
        </svg>
        <div style="display:flex;justify-content:center;flex-wrap:wrap;gap:14px;font-size:12px;">
            {for props.series.iter().map(|s|html! {<span><span style={format!("display:inline-block;width:10px;height:10px;background:{};margin-right:6px;border-radius:3px;",s.color)}></span>{s.name.clone()}</span>})}
        </div>
    </div>}
}
