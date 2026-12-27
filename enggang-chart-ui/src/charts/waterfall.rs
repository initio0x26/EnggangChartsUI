use crate::options::chart_theme::ChartTheme;
use yew::prelude::*;
#[derive(Clone, Debug, PartialEq)]
pub struct WaterfallItem {
    pub label: String,
    pub value: f64,
    pub is_total: bool,
}
#[derive(Clone, Debug, PartialEq)]
pub struct WaterfallInput {
    pub items: Vec<WaterfallItem>,
}
pub fn render(
    data: &WaterfallInput,
    title: &str,
    theme: &ChartTheme,
    width: f64,
    height: f64,
) -> Html {
    let n = data.items.len();
    if n == 0 {
        return html! {<div>{"No waterfall data"}</div>};
    }
    let w = width.max(300.0);
    let h = height.max(180.0);
    let l = 62.0;
    let r = w - 22.0;
    let t = 28.0;
    let b = h - 49.0;
    let mut run = 0.0_f64;
    let mut steps = Vec::new();
    let mut lo = 0.0_f64;
    let mut hi = 0.0_f64;
    for item in &data.items {
        let old = run;
        let v = if item.value.is_finite() {
            item.value
        } else {
            0.0
        };
        run = if item.is_total { v } else { run + v };
        let base = if item.is_total { 0.0 } else { old };
        lo = lo.min(base).min(run);
        hi = hi.max(base).max(run);
        steps.push((base, run, v, item.is_total));
    }
    if hi <= lo {
        hi = lo + 1.0;
    }
    let sy = |v: f64| b - (v - lo) / (hi - lo) * (b - t);
    let slot = (r - l) / n as f64;
    let bw = (slot * 0.62).min(45.0);
    let mut nodes = Vec::<Html>::new();
    // Grid dan angka Y-Axis
    for i in 0..=5 {
        let value = lo + (hi - lo) * i as f64 / 5.0;
        let yy = sy(value);

        nodes.push(html! {
            <g>
                <line
                    x1={l.to_string()}
                    x2={r.to_string()}
                    y1={yy.to_string()}
                    y2={yy.to_string()}
                    stroke={theme.grid.clone()}
                    stroke-dasharray="3 5"
                    opacity="0.5"
                />
                <text
                    x={(l - 8.0).to_string()}
                    y={(yy + 4.0).to_string()}
                    text-anchor="end"
                    font-size="10"
                    fill={theme.axis.clone()}
                >
                    {format!("{value:.1}")}
                </text>
            </g>
        });
    }

    // Garis nol
    if lo < 0.0 && hi > 0.0 {
        let zero_y = sy(0.0);

        nodes.push(html! {
            <line
                x1={l.to_string()}
                x2={r.to_string()}
                y1={zero_y.to_string()}
                y2={zero_y.to_string()}
                stroke="#94a3b8"
                stroke-width="1.5"
            />
        });
    }

    for (i, (base, end, delta, total)) in steps.iter().enumerate() {
        let x = l + (i as f64 + 0.5) * slot - bw / 2.0;
        let y0 = sy(*base);
        let y1 = sy(*end);
        let color = if *total {
            "#438fff"
        } else if *delta >= 0.0 {
            "#22c55e"
        } else {
            "#ef4444"
        };
        nodes.push(
            html!{
                <rect x={x.to_string()} y={y0.min(y1).to_string()} width={bw.to_string()} height={(y1-y0).abs().max(0.5).to_string()} rx="3" fill={color}>
                    <title>
                    {format!("{}: {:+.2}, total {:.2}",data.items[i].label,delta,end)}
                    </title>
                </rect>}
        );
        // Data label: total tanpa tanda, perubahan dengan +/-.
        let label = if *total {
            format!("{end:.1}")
        } else {
            format!("{delta:+.1}")
        };

        let label_y = if *total || *delta >= 0.0 {
            y0.min(y1) - 7.0
        } else {
            y0.max(y1) + 14.0
        };

        let label_y = label_y.clamp(t + 12.0, b - 5.0);

        nodes.push(html! {
            <text
                x={(x + bw / 2.0).to_string()}
                y={label_y.to_string()}
                text-anchor="middle"
                font-size="11"
                font-weight="600"
                fill="#e8f1ff"
                pointer-events="none"
            >
                {label}
            </text>
        });

        if i + 1 < n {
            nodes.push(html!{<line x1={(x+bw).to_string()} x2={(x+slot).to_string()} y1={sy(*end).to_string()} y2={sy(*end).to_string()} stroke={theme.grid.clone()} stroke-dasharray="3 3"/>});
        }
        nodes.push(html!{<text x={(x+bw/2.0).to_string()} y={(h-22.0).to_string()} text-anchor="middle" font-size="10" fill={theme.axis.clone()}>{data.items[i].label.clone()}</text>});
    }
    html! {<div class="eng-chart"><crate::style::ChartStyles/><h3>{title}</h3><svg viewBox={format!("0 0 {w} {h}")}>{for nodes}</svg></div>}
}
