#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ChartType { Line, Area, StepLine, Slope, Column, GroupedColumn, StackedColumn, StackedArea, PercentStackedColumn, PercentStackedArea, Bar, GroupedBar, StackedBar, Pie, Donut, Sparkline, Combo, Waterfall, Scatter }
#[derive(Clone,Debug,PartialEq)]
pub struct ChartSeries {pub name:String,pub values:Vec<f64>,pub color:Option<String>}
impl ChartSeries {
 pub fn new(name:impl Into<String>,values:Vec<f64>,color:impl Into<String>)->Self {Self{name:name.into(),values,color:Some(color.into())}}
 pub fn auto(name:impl Into<String>,values:Vec<f64>)->Self {Self{name:name.into(),values,color:None}}
}
#[derive(Clone,Debug,Default,PartialEq)]
pub struct ChartData {pub labels:Vec<String>,pub series:Vec<ChartSeries>}
impl ChartData {pub fn new(labels:Vec<String>,series:Vec<ChartSeries>)->Self{Self{labels,series}}}
