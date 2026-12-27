use yew::prelude::*;
use crate::{data::series::{ChartData,ChartSeries,ChartType},options::{chart_options::ChartOptions,chart_theme::ChartTheme},renderer::svg,style::ChartStyles};
#[derive(Properties,Clone,PartialEq)]
pub struct ChartProps {
 #[prop_or_default]pub waterfall_data:Option<crate::charts::waterfall::WaterfallInput>,
 #[prop_or_default]pub scatter_params:Option<crate::charts::scatter::ScatterParams>,
 #[prop_or_default]pub combo_series:Vec<crate::charts::combo_engine::ComboSeries>,
 #[prop_or_default]pub combo_options:crate::charts::combo_engine::ComboOptions,
 pub kind:ChartType,
 #[prop_or_default]pub title:String,
 #[prop_or_default]pub data:ChartData,
 #[prop_or_default]pub labels:Vec<String>,
 #[prop_or_default]pub values:Vec<f64>,
 #[prop_or_default]pub color:String,
 #[prop_or_default]pub options:ChartOptions,
 #[prop_or_default]pub theme:ChartTheme,
 #[prop_or(720.0)]pub width:f64,
 #[prop_or(340.0)]pub height:f64,
}
#[function_component(Chart)]
pub fn chart(props:&ChartProps)->Html{
 if props.kind == ChartType::Waterfall {
     return if let Some(input)=&props.waterfall_data {
         crate::charts::waterfall::render(input,&props.title,&props.theme,props.width,props.height)
     } else {html!{<div class="eng-chart-empty">{"Waterfall data required"}</div>}};
 }
 if props.kind == ChartType::Scatter {
     return if let Some(input)=&props.scatter_params {
         crate::charts::scatter::render_regression(input,&props.theme,props.width,props.height)
     } else {html!{<div class="eng-chart-empty">{"Scatter data required"}</div>}};
 }
 if props.kind == ChartType::Combo {
     let series = if props.combo_series.is_empty() {
         props.data.series.iter().map(|s| {
             let mut item = crate::charts::combo_engine::ComboSeries::line(&s.name, s.values.clone());
             item.color = s.color.clone();
             item
         }).collect()
     } else { props.combo_series.clone() };
     let labels = if props.data.labels.is_empty() { props.labels.clone() } else { props.data.labels.clone() };
     return html! { <crate::charts::zoom_combo::ZoomComboChart title={props.title.clone()} labels={labels} series={series} options={props.combo_options.clone()} width={props.width} height={props.height}/> };
 }
 let data=if props.data.series.is_empty(){ChartData::new(props.labels.clone(),vec![ChartSeries::new(if props.title.is_empty(){"Value"}else{&props.title},props.values.clone(),props.color.clone())])}else{props.data.clone()};
 let legend=if props.options.show_legend {html!{<div class="eng-chart-legend">{for data.series.iter().enumerate().map(|(i,s)|{let c=s.color.clone().filter(|v|!v.is_empty()).or_else(||props.theme.palette.get(i%props.theme.palette.len().max(1)).cloned()).unwrap_or_else(||"#438fff".into());html!{<span><i style={format!("background:{c}")}></i>{s.name.clone()}</span>}})}</div>}}else{Html::default()};
 html!{<div class="eng-chart"><ChartStyles/>{if props.title.is_empty(){Html::default()}else{html!{<h3>{props.title.clone()}</h3>}}}{svg::render(props.kind,&data,&props.options,&props.theme,props.width,props.height)}{legend}</div>}
}
