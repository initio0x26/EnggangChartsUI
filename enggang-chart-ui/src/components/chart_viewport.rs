use yew::prelude::*;

/// Scrollable presentation wrapper. Does not modify chart data, axes or zoom logic.
#[derive(Clone, Debug, PartialEq)]
pub struct ChartViewportOptions {
    pub max_height_px: u32,
    pub min_content_width_px: u32,
    pub horizontal_scroll: bool,
    pub vertical_scroll: bool,
    pub show_border: bool,
}
impl Default for ChartViewportOptions {
    fn default() -> Self {
        Self {
            max_height_px: 440,
            min_content_width_px: 0,
            horizontal_scroll: true,
            vertical_scroll: true,
            show_border: false,
        }
    }
}

#[derive(Properties, Clone, PartialEq)]
pub struct ChartViewportProps {
    #[prop_or_default]
    pub options: ChartViewportOptions,
    #[prop_or_default]
    pub children: Children,
    #[prop_or_default]
    pub class: Classes,
}

#[function_component(ChartViewport)]
pub fn chart_viewport(props: &ChartViewportProps) -> Html {
    let opts = &props.options;
    let overflow_x = if opts.horizontal_scroll { "auto" } else { "hidden" };
    let overflow_y = if opts.vertical_scroll { "auto" } else { "hidden" };
    let border = if opts.show_border { "1px solid #314258" } else { "none" };
    let outer_style = format!(
        "width:100%;max-width:100%;min-width:0;max-height:{}px;overflow-x:{};overflow-y:{};box-sizing:border-box;border:{};border-radius:8px;overscroll-behavior:contain;",
        opts.max_height_px.max(100), overflow_x, overflow_y, border
    );
    let inner_style = format!(
        "width:100%;min-width:{}px;box-sizing:border-box;",
        opts.min_content_width_px
    );
    html! {
        <div class={classes!("eng-chart-viewport", props.class.clone())} style={outer_style}>
            <div class="eng-chart-viewport-content" style={inner_style}>
                {for props.children.iter()}
            </div>
        </div>
    }
}
