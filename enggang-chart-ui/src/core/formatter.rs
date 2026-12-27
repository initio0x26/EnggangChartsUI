pub fn decimal(v:f64,precision:usize)->String{format!("{:.*}",precision.min(6),v)}
