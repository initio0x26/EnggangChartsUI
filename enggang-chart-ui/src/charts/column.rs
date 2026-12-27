use yew::prelude::*;
pub fn rect(x:f64,y0:f64,y1:f64,width:f64,color:&str,label:&str,value:f64)->Html{html!{<rect class="ec-bar" x={x.to_string()} y={y0.min(y1).to_string()} width={width.to_string()} height={(y1-y0).abs().max(0.5).to_string()} rx="3" fill={color.to_owned()}><title>{format!("{label}: {value:.2}")}</title></rect>}}
