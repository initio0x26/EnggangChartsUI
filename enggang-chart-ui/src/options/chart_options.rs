#[derive(Clone, Debug, PartialEq)]
pub struct ChartOptions {
    pub show_legend: bool,
    pub show_grid: bool,
    pub smooth: bool,
    pub show_values: bool,
    pub y_min: Option<f64>,
    pub y_max: Option<f64>,
    pub x_axis_label_rotation: i32,
}
impl Default for ChartOptions {
    fn default() -> Self {
        Self { show_legend: true, show_grid: true, smooth: true, show_values: false,
            y_min: None, y_max: None, x_axis_label_rotation: 0 }
    }
}
