use yew::prelude::*;
use crate::{data::series::{ChartData,ChartType},options::{chart_options::ChartOptions,chart_theme::ChartTheme},core::{scale,layout::Plot},charts::{line,area,column,bar,circular}};
pub fn render(kind:ChartType,data:&ChartData,opts:&ChartOptions,theme:&ChartTheme,width:f64,height:f64)->Html{
 let n=data.labels.len();if n==0||data.series.is_empty(){return html!{<div class="eng-chart-empty">{"No data"}</div>}}
 let w=width.max(300.0);let h=height.max(180.0);let mut plot=Plot::new(w,h);
   let rotation=if matches!(kind,ChartType::Bar|ChartType::GroupedBar|ChartType::StackedBar) { 0 } else { opts.x_axis_label_rotation.clamp(-90,90) };
   if rotation!=0 { plot.bottom=(h-95.0).max(plot.top+30.0); }
   let pw=plot.right-plot.left;let ph=plot.bottom-plot.top;
 if matches!(kind,ChartType::Pie|ChartType::Donut){let elements=circular::render(kind,data,theme,w,h);return html!{<svg viewBox={format!("0 0 {w} {h}")} role="img" aria-label="Chart">{for elements}</svg>};}
 let horizontal=matches!(kind,ChartType::Bar|ChartType::GroupedBar|ChartType::StackedBar);
 let stacked=matches!(kind,ChartType::StackedColumn|ChartType::StackedBar|ChartType::StackedArea|ChartType::PercentStackedColumn|ChartType::PercentStackedArea);
 let percent=matches!(kind,ChartType::PercentStackedColumn|ChartType::PercentStackedArea);
 let mut positive=vec![0.0;n];let mut negative=vec![0.0;n];let mut totals=vec![0.0;n];
 for s in &data.series{for i in 0..n{totals[i]+=scale::finite(*s.values.get(i).unwrap_or(&0.0)).max(0.0)}}
 let (lo,hi)=if percent{(0.0,100.0)}else if stacked{let mut sums=vec![(0.0_f64,0.0_f64);n];for s in &data.series{for (i,v) in s.values.iter().take(n).enumerate(){let v=scale::finite(*v);if v>=0.0{sums[i].0+=v}else{sums[i].1+=v}}}scale::bounds(sums.iter().flat_map(|(p,q)|[*p,*q]),opts.y_min,opts.y_max)}else{scale::bounds(data.series.iter().flat_map(|s|s.values.iter().copied()),opts.y_min,opts.y_max)};
 let y=|v:f64|plot.bottom-(v-lo)/(hi-lo)*ph;let x=|i:usize|plot.left+(i as f64+0.5)*pw/n as f64;
 let mut elements:Vec<Html>=Vec::new();
 if opts.show_grid{for i in 0..5{let yy=plot.top+ph*i as f64/4.0;elements.push(html!{<g><line x1={plot.left.to_string()} x2={plot.right.to_string()} y1={yy.to_string()} y2={yy.to_string()} stroke={theme.grid.clone()} stroke-dasharray="3 5"/><text x="3" y={(yy+4.0).to_string()} font-size="10" fill={theme.axis.clone()}>{format!("{:.1}",hi-(hi-lo)*i as f64/4.0)}</text></g>});}}
 for (j,s) in data.series.iter().enumerate(){let color=s.color.clone().filter(|v|!v.is_empty()).or_else(||theme.palette.get(j%theme.palette.len().max(1)).cloned()).unwrap_or_else(||"#438fff".into());
 if matches!(kind,ChartType::Line|ChartType::Area|ChartType::StepLine|ChartType::Slope|ChartType::Sparkline|ChartType::StackedArea|ChartType::PercentStackedArea){
 let (tops,bases)=area::points(&s.values,&mut positive,&totals,percent,stacked);let tops:Vec<_>=tops.iter().enumerate().map(|(i,v)|(x(i),y(*v))).collect();let bases:Vec<_>=bases.iter().enumerate().map(|(i,v)|(x(i),y(*v))).collect();elements.extend(line::render(kind,&tops,&bases,&color,opts.smooth,&data.labels,&s.values));
 }else{
 let grouped=matches!(kind,ChartType::GroupedColumn|ChartType::GroupedBar|ChartType::Column|ChartType::Bar);let group_count=if grouped{data.series.len()}else{1};let slot=if horizontal{ph/n as f64}else{pw/n as f64};let bw=(slot*0.72/group_count as f64).min(40.0);
 for i in 0..n{let v=scale::finite(*s.values.get(i).unwrap_or(&0.0));let vv=if percent{if totals[i]>0.0{v.max(0.0)/totals[i]*100.0}else{0.0}}else{v};let base=if stacked{if vv>=0.0{let b=positive[i];positive[i]+=vv;b}else{let b=negative[i];negative[i]+=vv;b}}else{0.0};let end=base+vv;let label=format!("{} / {}",data.labels[i],s.name);
 if horizontal{let x0=plot.left+(base-lo)/(hi-lo)*pw;let x1=plot.left+(end-lo)/(hi-lo)*pw;let yy=plot.top+(i as f64+0.5)*ph/n as f64-bw*group_count as f64/2.0+if grouped{j as f64*bw}else{0.0};elements.push(bar::rect_with_label(x0,x1,yy,bw,&color,&label,v,opts.show_values,plot.left,plot.right));}
 else{let x0=x(i)-bw*group_count as f64/2.0+if grouped{j as f64*bw}else{0.0};elements.push(column::rect(x0,y(base),y(end),bw,&color,&label,v));}
 }
 }
 }
 if kind!=ChartType::Sparkline{for (i,label) in data.labels.iter().enumerate().filter(|(i,_)|*i%(n/8).max(1)==0){let xx=x(i);let yy=if rotation==0{h-18.0}else{plot.bottom+10.0};
   let anchor=if rotation==0{"middle"}else if rotation>0{"start"}else{"end"};
   let transform=format!("rotate({rotation} {xx} {yy})");
   elements.push(html!{<text x={xx.to_string()} y={yy.to_string()} transform={transform} font-size="10" text-anchor={anchor} fill={theme.axis.clone()}>{label.chars().take(16).collect::<String>()}</text>});}}
 html!{<svg viewBox={format!("0 0 {w} {h}")} role="img" aria-label="Chart">{for elements}</svg>}
}
