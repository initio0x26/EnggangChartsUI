use yew::prelude::*;
#[derive(Clone,Debug,PartialEq)]
pub struct ParetoItem {pub label:String,pub value:f64}
impl ParetoItem {pub fn new(label:impl Into<String>,value:f64)->Self{Self{label:label.into(),value}}}
#[derive(Properties,Clone,PartialEq)]
pub struct ParetoProps {pub items:Vec<ParetoItem>,#[prop_or(760.0)]pub width:f64,#[prop_or(340.0)]pub height:f64}
#[function_component(ParetoChart)]
pub fn pareto_chart(p:&ParetoProps)->Html{
    let mut items:Vec<_>=p.items.iter().filter(|x|x.value.is_finite()&&x.value>0.0).cloned().collect();
    items.sort_by(|a,b|b.value.total_cmp(&a.value));
    if items.is_empty(){return html!{<p>{"No positive Pareto data"}</p>}}
    let n=items.len();let sum:f64=items.iter().map(|x|x.value).sum();let max=items[0].value;
    let w=p.width.max(350.0);let h=p.height.max(240.0);let l=54.0;let r=w-52.0;let t=25.0;let b=h-68.0;
    let pw=r-l;let ph=b-t;let slot=pw/n as f64;let mut cumulative=0.0;let mut points=Vec::new();
    let bars:Vec<Html>=items.iter().enumerate().map(|(i,item)|{
        let x=l+(i as f64+0.14)*slot;let bh=item.value/max*ph;
        cumulative+=item.value;let percent=cumulative/sum*100.0;
        let px=l+(i as f64+0.5)*slot;let py=b-percent/100.0*ph;points.push((px,py));
        html!{<g><rect x={x.to_string()} y={(b-bh).to_string()} width={(slot*0.72).to_string()} height={bh.to_string()} fill="#438fff"><title>{format!("{}: {:.1} ({percent:.1}% cumulative)",item.label,item.value)}</title></rect>
            <text x={px.to_string()} y={(b+12.0).to_string()} transform={format!("rotate(-40 {px} {})",b+12.0)} font-size="9" text-anchor="end" fill="#b9c9dc">{item.label.clone()}</text></g>}
    }).collect();
    let path=points.iter().enumerate().map(|(i,(x,y))|format!("{} {x:.2} {y:.2}",if i==0{"M"}else{"L"})).collect::<Vec<_>>().join(" ");
    html!{<svg viewBox={format!("0 0 {w} {h}")} style="width:100%;height:auto;display:block;" role="img" aria-label="Pareto chart">
        {for (0..=4).map(|i|{let y=b-i as f64*ph/4.0;html!{<g><line x1={l.to_string()} x2={r.to_string()} y1={y.to_string()} y2={y.to_string()} stroke="#32465d" stroke-dasharray="3 5"/><text x="46" y={(y+4.0).to_string()} text-anchor="end" fill="#9fb3cb" font-size="10">{format!("{:.0}",max*i as f64/4.0)}</text><text x={(r+6.0).to_string()} y={(y+4.0).to_string()} fill="#9fb3cb" font-size="10">{format!("{}%",i*25)}</text></g>}})}
        {for bars}<path d={path} fill="none" stroke="#f59e0b" stroke-width="2.5"/>
        {for points.iter().map(|(x,y)|html!{<circle cx={x.to_string()} cy={y.to_string()} r="3" fill="#f59e0b"/>})}
    </svg>}
}
