pub fn finite(v:f64)->f64 {if v.is_finite(){v}else{0.0}}
pub fn bounds(values:impl Iterator<Item=f64>,min:Option<f64>,max:Option<f64>)->(f64,f64){
 let(mut lo,mut hi)=(0.0_f64,0.0_f64);
 for v in values{let v=finite(v);lo=lo.min(v);hi=hi.max(v)}
 if let Some(v)=min.filter(|v|v.is_finite()){lo=v}
 if let Some(v)=max.filter(|v|v.is_finite()){hi=v}
 if hi<=lo{hi=lo+1.0}(lo,hi)
}
