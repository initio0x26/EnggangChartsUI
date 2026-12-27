pub fn path(points:&[(f64,f64)],smooth:bool,step:bool)->String{
 if points.is_empty(){return String::new()}
 let mut d=format!("M {:.2} {:.2}",points[0].0,points[0].1);
 for i in 1..points.len(){let(x,y)=points[i];let(px,py)=points[i-1];
  if step{d.push_str(&format!(" H {x:.2} V {y:.2}"));}
  else if smooth{let mid=(px+x)/2.0;d.push_str(&format!(" C {mid:.2} {py:.2} {mid:.2} {y:.2} {x:.2} {y:.2}"));}
  else{d.push_str(&format!(" L {x:.2} {y:.2}"));}
 }d
}
pub fn polar(cx:f64,cy:f64,r:f64,a:f64)->(f64,f64){let t=(a-90.0).to_radians();(cx+r*t.cos(),cy+r*t.sin())}
pub fn arc(cx:f64,cy:f64,inner:f64,outer:f64,a:f64,b:f64)->String{
 let(x1,y1)=polar(cx,cy,outer,a);let(x2,y2)=polar(cx,cy,outer,b);let(x3,y3)=polar(cx,cy,inner,b);let(x4,y4)=polar(cx,cy,inner,a);
 let large=if b-a>180.0{1}else{0};
 if inner==0.0{format!("M {cx:.2} {cy:.2} L {x1:.2} {y1:.2} A {outer:.2} {outer:.2} 0 {large} 1 {x2:.2} {y2:.2} Z")}
 else{format!("M {x1:.2} {y1:.2} A {outer:.2} {outer:.2} 0 {large} 1 {x2:.2} {y2:.2} L {x3:.2} {y3:.2} A {inner:.2} {inner:.2} 0 {large} 0 {x4:.2} {y4:.2} Z")}
}

#[cfg(test)] mod tests {use super::*;#[test]fn empty_path(){assert!(path(&[],false,false).is_empty());}#[test]fn line_path(){assert!(path(&[(1.0,2.0),(3.0,4.0)],false,false).contains(" L "));}#[test]fn donut_arc(){assert!(arc(100.0,100.0,30.0,50.0,0.0,90.0).contains(" A "));}}
