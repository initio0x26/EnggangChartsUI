use yew::prelude::*;
use crate::options::chart_theme::ChartTheme;
#[derive(Clone,Debug,PartialEq)]
pub struct ScatterParams {pub points:Vec<(f64,f64)>,pub scatter_name:String,pub trend_name:String,pub scatter_color:String,pub line_color:String,pub x_axis_name:String,pub y_axis_name:String}
pub fn render_regression(p:&ScatterParams,theme:&ChartTheme,width:f64,height:f64)->Html{
 let pts:Vec<(f64,f64)>=p.points.iter().copied().filter(|(x,y)|x.is_finite()&&y.is_finite()).collect();if pts.is_empty(){return html!{<div>{"No scatter data"}</div>}}
 let w=width.max(300.0);let h=height.max(180.0);let l=62.0;let r=w-30.0;let t=28.0;let b=h-49.0;
 let minx=pts.iter().map(|v|v.0).fold(f64::INFINITY,f64::min);let maxx=pts.iter().map(|v|v.0).fold(f64::NEG_INFINITY,f64::max);let miny=pts.iter().map(|v|v.1).fold(f64::INFINITY,f64::min);let maxy=pts.iter().map(|v|v.1).fold(f64::NEG_INFINITY,f64::max);
 let sx=|x:f64|l+(x-minx)/(maxx-minx).max(1e-9)*(r-l);let sy=|y:f64|b-(y-miny)/(maxy-miny).max(1e-9)*(b-t);
 let n=pts.len() as f64;let mx=pts.iter().map(|v|v.0).sum::<f64>()/n;let my=pts.iter().map(|v|v.1).sum::<f64>()/n;let den=pts.iter().map(|v|(v.0-mx).powi(2)).sum::<f64>();let slope=if den>1e-12{pts.iter().map(|v|(v.0-mx)*(v.1-my)).sum::<f64>()/den}else{0.0};let intercept=my-slope*mx;
 let trend=format!("M {:.2} {:.2} L {:.2} {:.2}",sx(minx),sy(slope*minx+intercept),sx(maxx),sy(slope*maxx+intercept));let dots=pts.iter().map(|(x,y)|html!{<circle cx={sx(*x).to_string()} cy={sy(*y).to_string()} r="4" fill={p.scatter_color.clone()}><title>{format!("X: {:.2}, Y: {:.2}",x,y)}</title></circle>});
 html!{<div class="eng-chart"><crate::style::ChartStyles/><svg viewBox={format!("0 0 {w} {h}")}><text x={l.to_string()} y="16" font-size="11" fill={theme.axis.clone()}>{p.y_axis_name.clone()}</text><text x={r.to_string()} y={(h-10.0).to_string()} text-anchor="end" font-size="11" fill={theme.axis.clone()}>{p.x_axis_name.clone()}</text>{for dots}<path d={trend} fill="none" stroke={p.line_color.clone()} stroke-width="2.5" stroke-dasharray="6 4"/></svg><div>{format!("{} / {}: y={:.3}x{:+.3}",p.scatter_name,p.trend_name,slope,intercept)}</div></div>}
}
