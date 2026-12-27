#[derive(Clone,Debug,PartialEq)]
pub struct ChartTheme {pub foreground:String,pub axis:String,pub grid:String,pub palette:Vec<String>}
impl Default for ChartTheme {fn default()->Self{Self{foreground:"#eaf1ff".into(),axis:"#95abc4".into(),grid:"#32465d".into(),palette:vec!["#438fff".into(),"#16bf99".into(),"#ff9b22".into(),"#a875ff".into(),"#fa647b".into()]}}}
