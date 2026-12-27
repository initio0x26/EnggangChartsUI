use yew::prelude::*;
pub fn rect(x0:f64,x1:f64,y:f64,height:f64,color:&str,label:&str,value:f64)->Html{html!{<rect class="ec-bar" x={x0.min(x1).to_string()} y={y.to_string()} width={(x1-x0).abs().max(0.5).to_string()} height={height.to_string()} rx="3" fill={color.to_owned()}><title>{format!("{label}: {value:.2}")}</title></rect>}}

/// Horizontal bar with an optional end-of-bar value label.
pub fn rect_with_label(x0: f64, x1: f64, y: f64, height: f64, color: &str,
    label: &str, value: f64, show_value: bool, left: f64, right: f64) -> Html {
    let end = x1.clamp(left, right);
    let positive = value >= 0.0;
    let outside = if positive { end + 5.0 } else { end - 5.0 };
    let fits = if positive { outside + 30.0 <= right } else { outside - 30.0 >= left };
    let label_x = if fits { outside } else if positive { end - 5.0 } else { end + 5.0 };
    let anchor = if positive { if fits { "start" } else { "end" } } else if fits { "end" } else { "start" };
    html! { <g>
        {rect(x0, x1, y, height, color, label, value)}
        {if show_value { html! { <text x={label_x.to_string()} y={(y+height/2.0+3.5).to_string()}
            text-anchor={anchor} font-size="10" fill="#e8f1ff" pointer-events="none">
            {format!("{value:.1}")}</text> } } else { Html::default() }}
    </g> }
}
