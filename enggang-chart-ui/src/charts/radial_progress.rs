//! Reusable radial progress indicators for Yew/SVG.
use yew::prelude::*;

#[derive(Clone, Debug, PartialEq)]
pub struct RadialProgressItem {
    pub label: String,
    pub percent: f64,
    pub color: String,
}
impl RadialProgressItem {
    pub fn new(label: impl Into<String>, percent: f64, color: impl Into<String>) -> Self {
        Self { label: label.into(), percent, color: color.into() }
    }
}

#[derive(Properties, Clone, PartialEq)]
pub struct RadialProgressProps {
    pub items: Vec<RadialProgressItem>,
    #[prop_or(126.0)] pub size: f64,
    #[prop_or(11.0)] pub stroke_width: f64,
    #[prop_or(String::from("#26364d"))] pub track_color: String,
    #[prop_or(false)] pub show_decimal: bool,
}

#[function_component(RadialProgressChart)]
pub fn radial_progress_chart(props: &RadialProgressProps) -> Html {
    let size = if props.size.is_finite() { props.size.clamp(80.0, 360.0) } else { 126.0 };
    let stroke = if props.stroke_width.is_finite() { props.stroke_width.clamp(3.0, size / 5.0) } else { 11.0 };
    let radius = (size - stroke) / 2.0 - 2.0;
    let circumference = 2.0 * std::f64::consts::PI * radius;
    html! {
        <div class="eng-radial-list" style="display:flex;flex-wrap:wrap;gap:18px;align-items:flex-start;">
        {for props.items.iter().map(|item| {
            let value = if item.percent.is_finite() { item.percent.clamp(0.0,100.0) } else { 0.0 };
            let offset = circumference * (1.0 - value / 100.0);
            let text = if props.show_decimal { format!("{value:.1}%") } else { format!("{value:.0}%") };
            let color = if item.color.trim().is_empty() { "#438fff" } else { item.color.as_str() };
            html! {
                <div style={format!("width:{size}px;text-align:center;color:#eaf1ff;font-family:system-ui,sans-serif;")}>
                    <div style="font-size:12px;margin-bottom:5px;">{item.label.clone()}</div>
                    <svg viewBox={format!("0 0 {size} {size}")} role="img" aria-label={format!("{}: {}",item.label,text)}>
                        <circle cx={(size/2.0).to_string()} cy={(size/2.0).to_string()} r={radius.to_string()}
                            stroke={props.track_color.clone()} stroke-width={stroke.to_string()} fill="none"/>
                        <circle cx={(size/2.0).to_string()} cy={(size/2.0).to_string()} r={radius.to_string()}
                            stroke={color.to_string()} stroke-width={stroke.to_string()} fill="none"
                            stroke-linecap="round" stroke-dasharray={circumference.to_string()}
                            stroke-dashoffset={offset.to_string()}
                            transform={format!("rotate(-90 {} {})",size/2.0,size/2.0)}/>
                        <text x={(size/2.0).to_string()} y={(size/2.0+7.0).to_string()}
                            text-anchor="middle" font-size="22" font-weight="700" fill="#eaf1ff">{text.clone()}</text>
                        <title>{format!("{}: {}",item.label,text)}</title>
                    </svg>
                </div>
            }
        })}
        </div>
    }
}
