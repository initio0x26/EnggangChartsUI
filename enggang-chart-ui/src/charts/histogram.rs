use yew::prelude::*;
#[derive(Properties,Clone,PartialEq)]
pub struct HistogramProps {
    pub values: Vec<f64>,
    #[prop_or(10)] pub bins: usize,
    #[prop_or(String::from("#438fff"))] pub color: String,
    #[prop_or(720.0)] pub width: f64,
    #[prop_or(320.0)] pub height: f64,
}
#[function_component(HistogramChart)]
pub fn histogram_chart(p:&HistogramProps)->Html {
    let values:Vec<f64>=p.values.iter().copied().filter(|v|v.is_finite()).collect();
    if values.is_empty(){return html!{<p>{"No finite samples"}</p>}}
    let n=p.bins.clamp(1,100);let lo=values.iter().copied().fold(f64::INFINITY,f64::min);
    let hi=values.iter().copied().fold(f64::NEG_INFINITY,f64::max);
    let span=(hi-lo).max(1e-9);let mut counts=vec![0usize;n];
    for v in &values {let i=(((v-lo)/span*n as f64).floor() as usize).min(n-1);counts[i]+=1;}
    let w=p.width.max(320.0);let h=p.height.max(220.0);let left=52.0;let right=w-20.0;
    let top=25.0;let bottom=h-50.0;let pw=right-left;let ph=bottom-top;
    let ymax=counts.iter().copied().max().unwrap_or(1).max(1) as f64;
    let bw=pw/n as f64;
    html!{<svg viewBox={format!("0 0 {w} {h}")} style="width:100%;height:auto;display:block;" role="img" aria-label="Histogram">
        {for (0..=4).map(|i|{let y=bottom-i as f64*ph/4.0;html!{<g><line x1={left.to_string()} x2={right.to_string()} y1={y.to_string()} y2={y.to_string()} stroke="#32465d" stroke-dasharray="3 5"/><text x="44" y={(y+4.0).to_string()} text-anchor="end" fill="#9fb3cb" font-size="10">{format!("{:.0}",ymax*i as f64/4.0)}</text></g>}})}
        {for counts.iter().enumerate().map(|(i,c)|{let x=left+i as f64*bw;let bh=*c as f64/ymax*ph;
            let a=lo+span*i as f64/n as f64;let b=lo+span*(i+1) as f64/n as f64;
            html!{<g><rect x={(x+1.0).to_string()} y={(bottom-bh).to_string()} width={(bw-2.0).max(1.0).to_string()} height={bh.max(0.5).to_string()} fill={p.color.clone()}><title>{format!("{a:.1} - {b:.1}: {c} samples")}</title></rect><text x={(x+bw/2.0).to_string()} y={(bottom+17.0).to_string()} text-anchor="middle" font-size="9" fill="#9fb3cb">{format!("{a:.0}")}</text></g>}})}
        <text x={(w/2.0).to_string()} y={(h-7.0).to_string()} text-anchor="middle" font-size="11" fill="#9fb3cb">{"Value (bin start)"}</text>
    </svg>}
}
