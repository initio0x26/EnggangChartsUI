use yew::prelude::*;
pub fn crosshair(x: f64, top: f64, bottom: f64) -> Html {
    html! {<line x1={x.to_string()} x2={x.to_string()} y1={top.to_string()} y2={bottom.to_string()} stroke="#64748b" stroke-width="1" stroke-dasharray="4 4" pointer-events="none"/>}
}
