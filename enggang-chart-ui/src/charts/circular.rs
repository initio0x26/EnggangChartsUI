use yew::prelude::*;
use crate::{core::{geometry,scale},data::series::{ChartData,ChartType},options::chart_theme::ChartTheme};
pub fn render(kind:ChartType,data:&ChartData,theme:&ChartTheme,w:f64,h:f64)->Vec<Html>{
 let values:Vec<f64>=data.series.iter().map(|s|s.values.iter().map(|v|scale::finite(*v).max(0.0)).sum()).collect();let sum:f64=values.iter().sum();let mut angle=0.0;let mut out=Vec::new();
 for (j,v) in values.iter().enumerate(){let fraction=if sum>0.0{v/sum}else{0.0};if fraction<=0.0{continue;}let next=angle+fraction*360.0;let inner=if kind==ChartType::Donut{h.min(w)*0.19}else{0.0};let outer=h.min(w)*0.32;let color=data.series[j].color.clone().filter(|c|!c.is_empty()).or_else(||theme.palette.get(j%theme.palette.len().max(1)).cloned()).unwrap_or_else(||"#438fff".into());let pieces=if fraction>0.9999{vec![(angle,angle+180.0),(angle+180.0,angle+359.999)]}else{vec![(angle,next-0.001)]};for (a,b) in pieces{let d=geometry::arc(w/2.0,h/2.0,inner,outer,a,b);out.push(html!{<path class="ec-slice" d={d} fill={color.clone()}><title>{format!("{}: {:.2} ({:.1}%)",data.series[j].name,v,fraction*100.0)}</title></path>});}angle=next;
 }out
}
