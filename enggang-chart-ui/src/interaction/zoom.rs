pub fn clamp_window(start:usize,count:usize,total:usize,min_points:usize)->(usize,usize){if total==0{return(0,0)}let count=count.max(min_points.max(1).min(total)).min(total);let start=start.min(total-count);(start,start+count)}

// Optional wheel-zoom / drag-pan wrapper for AdvancedComboChart.
// No changes to existing combo_engine.rs rendering code are required.
use crate::charts::combo_engine::{AdvancedComboChart, ComboOptions, ComboSeries};
use web_sys::HtmlElement;
use yew::prelude::*;

#[derive(Properties, Clone, PartialEq)]
pub struct ZoomComboProps {
    pub title: String,
    pub labels: Vec<String>,
    pub series: Vec<ComboSeries>,
    #[prop_or_default]
    pub options: ComboOptions,
    #[prop_or(820.0)]
    pub width: f64,
    #[prop_or(360.0)]
    pub height: f64,
}


#[function_component(ZoomComboChart)]
pub fn zoom_combo_chart(props: &ZoomComboProps) -> Html {
    let range = use_state(|| None::<(usize, usize)>);
    let drag = use_state(|| None::<(i32, usize, usize)>);
    let container = use_node_ref();
    let total = props.labels.len();
    let (start, end) = (*range)
        .map(|(s, e)| {
            clamp_window(
                s,
                e.saturating_sub(s),
                total,
                props.options.min_visible_points,
            )
        })
        .unwrap_or((0, total));
    let visible_count = end.saturating_sub(start);

    let onwheel = {
        let range = range.clone();
        let drag = drag.clone();
        let enable = props.options.enable_zoom;
        let minimum = props.options.min_visible_points;
        Callback::from(move |e: WheelEvent| {
            if !enable || total == 0 {
                return;
            }
            e.prevent_default();
            let count = end - start;
            let step = (count / 5).max(1);
            let new_count = if e.delta_y() < 0.0 {
                count.saturating_sub(step)
            } else {
                count.saturating_add(step)
            };
            let center = start + count / 2;
            let (s, t) = clamp_window(
                center.saturating_sub(new_count / 2),
                new_count,
                total,
                minimum,
            );
            range.set(if (s, t) == (0, total) {
                None
            } else {
                Some((s, t))
            });
            drag.set(None);
        })
    };
    let onmousedown = {
        let drag = drag.clone();
        let enable = props.options.enable_pan;
        Callback::from(move |e: MouseEvent| {
            if enable && visible_count < total && e.button() == 0 {
                drag.set(Some((e.client_x(), start, end)));
            }
        })
    };
    let onmousemove = {
        let drag = drag.clone();
        let range = range.clone();
        let container = container.clone();
        Callback::from(move |e: MouseEvent| {
            let Some((initial_x, initial_start, initial_end)) = *drag else {
                return;
            };
            if e.buttons() & 1 == 0 {
                drag.set(None);
                return;
            }
            let Some(element) = container.cast::<HtmlElement>() else {
                return;
            };
            let width = element.client_width().max(1) as f64;
            let count = initial_end - initial_start;
            let shift = ((initial_x - e.client_x()) as f64 / width * count as f64).round() as isize;
            let max_start = total.saturating_sub(count) as isize;
            let next = (initial_start as isize + shift).clamp(0, max_start) as usize;
            range.set(Some((next, next + count)));
        })
    };
    let onmouseup = {
        let drag = drag.clone();
        Callback::from(move |_: MouseEvent| drag.set(None))
    };
    let onmouseleave = {
        let drag = drag.clone();
        Callback::from(move |_: MouseEvent| drag.set(None))
    };
    let onreset = {
        let range = range.clone();
        let drag = drag.clone();
        Callback::from(move |_| {
            range.set(None);
            drag.set(None);
        })
    };

    // Keep original series indices stable inside each visible window.
    // This also makes stacking, auto-scaling, tooltip, legend and labels
    // operate on the same visible data, without altering their renderer.
    let labels = props.labels[start..end].to_vec();
    let series: Vec<ComboSeries> = props
        .series
        .iter()
        .map(|s| {
            let mut next = s.clone();
            next.values = (start..end)
                .map(|i| s.values.get(i).copied().unwrap_or(0.0))
                .collect();
            next
        })
        .collect();
    let options = props.options.clone();
    html! {
        <div ref={container} class="eng-zoom-wrapper" {onwheel} {onmousedown} {onmousemove} {onmouseup} {onmouseleave}>
            <style>{crate::style::ZOOM_CSS}</style>
            {if props.options.enable_zoom || props.options.enable_pan {html!{
                <div class="eng-zoom-toolbar">
                    <span>{format!("{}-{} / {}",if total==0{0}else{start+1},end,total)}</span>
                    <button type="button" onclick={onreset} disabled={start==0 && end==total}>{"Reset Zoom"}</button>
                </div>
            }}else{Html::default()}}
            <AdvancedComboChart title={props.title.clone()} labels={labels} series={series} options={options} width={props.width} height={props.height}/>
        </div>
    }
}

#[cfg(test)] mod tests {use super::*;#[test]fn clamp(){assert_eq!(clamp_window(99,2,12,3),(9,12));assert_eq!(clamp_window(0,0,0,6),(0,0));}}
