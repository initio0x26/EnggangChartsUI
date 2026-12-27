use yew::prelude::*;
use crate::{core::geometry, data::series::ChartType};
pub fn render(kind:ChartType, tops:&[(f64,f64)],bases:&[(f64,f64)],color:&str,smooth:bool,labels:&[String],values:&[f64])->Vec<Html>{
 let step=kind==ChartType::StepLine;let path=geometry::path(tops,smooth&&!step,step);let mut out=Vec::new();
 if matches!(kind,ChartType::Area|ChartType::StackedArea|ChartType::PercentStackedArea){let mut fill=path.clone();for (x,y) in bases.iter().rev(){fill.push_str(&format!(" L {x:.2} {y:.2}"));}fill.push_str(" Z");out.push(html!{<path d={fill} fill={color.to_owned()} fill-opacity="0.19"/>});}
 out.push(html!{<path d={path} fill="none" stroke={color.to_owned()} stroke-width="2.6" stroke-linecap="round"/>});
 if kind!=ChartType::Sparkline{for (i,(x,y)) in tops.iter().enumerate(){out.push(html!{<circle cx={x.to_string()} cy={y.to_string()} r="3" fill={color.to_owned()}><title>{format!("{}: {:.2}",labels.get(i).map(String::as_str).unwrap_or(""),values.get(i).unwrap_or(&0.0))}</title></circle>});}}
 out
}
