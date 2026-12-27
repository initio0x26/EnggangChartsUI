//! Three-stage material flow Sankey: source -> destination, proportional ribbons.
use std::collections::BTreeMap;
use yew::prelude::*;
#[derive(Clone,Debug,PartialEq)]
pub struct SankeyFlow {pub source:String,pub target:String,pub value:f64}
impl SankeyFlow {pub fn new(source:impl Into<String>,target:impl Into<String>,value:f64)->Self{Self{source:source.into(),target:target.into(),value}}}
#[derive(Properties,Clone,PartialEq)]
pub struct SankeyProps {pub flows:Vec<SankeyFlow>,#[prop_or(820.0)]pub width:f64,#[prop_or(420.0)]pub height:f64}
#[function_component(SankeyChart)]
pub fn sankey_chart(p:&SankeyProps)->Html {
    let flows:Vec<_>=p.flows.iter().filter(|f|f.value.is_finite()&&f.value>0.0&&f.source!=f.target).collect();
    if flows.is_empty(){return html!{<p>{"No positive flows"}</p>}}
    let mut src=BTreeMap::<String,f64>::new();let mut dst=BTreeMap::<String,f64>::new();
    for f in &flows {*src.entry(f.source.clone()).or_default()+=f.value;*dst.entry(f.target.clone()).or_default()+=f.value;}
    let w=p.width.max(400.0);let h=p.height.max(250.0);let top=35.0;let bottom=h-30.0;
    let total:f64=flows.iter().map(|f|f.value).sum();let max_nodes=src.len().max(dst.len());
    let gap=10.0;let usable=(bottom-top-gap*(max_nodes.saturating_sub(1) as f64)).max(30.0);
    let scale=usable/total;let lx=115.0;let rx=w-135.0;let nw=18.0;
    let mut source_pos=BTreeMap::<String,(f64,f64)>::new();let mut target_pos=BTreeMap::<String,(f64,f64)>::new();
    let mut cursor=top;
    for (name,value) in &src {let height=value*scale;source_pos.insert(name.clone(),(cursor,height));cursor+=height+gap;}
    cursor=top;
    for (name,value) in &dst {let height=value*scale;target_pos.insert(name.clone(),(cursor,height));cursor+=height+gap;}
    let mut src_used=BTreeMap::<String,f64>::new();let mut dst_used=BTreeMap::<String,f64>::new();
    let ribbons:Vec<Html>=flows.iter().map(|f|{
        let (sy,_)=source_pos[&f.source];let (ty,_)=target_pos[&f.target];let thick=f.value*scale;
        let y1=sy+src_used.get(&f.source).copied().unwrap_or(0.0);
        let y2=ty+dst_used.get(&f.target).copied().unwrap_or(0.0);
        *src_used.entry(f.source.clone()).or_default()+=thick;*dst_used.entry(f.target.clone()).or_default()+=thick;
        let x1=lx+nw;let x2=rx;let mid=(x1+x2)/2.0;
        let d=format!("M {x1:.2} {y1:.2} C {mid:.2} {y1:.2} {mid:.2} {y2:.2} {x2:.2} {y2:.2} L {x2:.2} {:.2} C {mid:.2} {:.2} {mid:.2} {:.2} {x1:.2} {:.2} Z",y2+thick,y2+thick,y1+thick,y1+thick);
        html!{<path d={d} fill="#438fff" fill-opacity="0.32" stroke="#438fff" stroke-opacity="0.45"><title>{format!("{} -> {}: {:.1}",f.source,f.target,f.value)}</title></path>}
    }).collect();
    html!{<svg viewBox={format!("0 0 {w} {h}")} style="width:100%;height:auto;display:block;" role="img" aria-label="Material flow Sankey">
        {for ribbons}
        {for source_pos.iter().map(|(name,(y,height))|html!{<g><rect x={lx.to_string()} y={y.to_string()} width={nw.to_string()} height={height.to_string()} rx="2" fill="#16bf99"/><text x={(lx-7.0).to_string()} y={(y+height/2.0+4.0).to_string()} text-anchor="end" font-size="11" fill="#d9e9ff">{name.clone()}</text></g>})}
        {for target_pos.iter().map(|(name,(y,height))|html!{<g><rect x={rx.to_string()} y={y.to_string()} width={nw.to_string()} height={height.to_string()} rx="2" fill="#ff9b22"/><text x={(rx+nw+7.0).to_string()} y={(y+height/2.0+4.0).to_string()} font-size="11" fill="#d9e9ff">{name.clone()}</text></g>})}
    </svg>}
}
