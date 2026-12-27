//! Statistical chart extension point. Regression is implemented in scatter.rs.
/// Population mean for finite values.
pub fn mean(values:&[f64])->Option<f64>{let values:Vec<_>=values.iter().copied().filter(|v|v.is_finite()).collect();if values.is_empty(){None}else{Some(values.iter().sum::<f64>()/values.len() as f64)}}
