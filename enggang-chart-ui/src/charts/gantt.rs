use yew::prelude::*;

#[derive(Clone, Debug, PartialEq)]
pub struct GanttTask {
    pub equipment: String,
    pub activity: String,
    pub start_minute: u32,
    pub end_minute: u32,
    pub progress: f64,
    pub status: GanttStatus,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum GanttStatus { Planned, Running, Completed, Delayed }
impl GanttStatus {
    fn color(self) -> &'static str { match self { Self::Planned => "#f59e0b", Self::Running => "#20c5b5", Self::Completed => "#22c55e", Self::Delayed => "#f05b64" } }
    fn label(self) -> &'static str { match self { Self::Planned => "Planned", Self::Running => "Running", Self::Completed => "Completed", Self::Delayed => "Delayed" } }
}
impl GanttTask {
    pub fn new(equipment: impl Into<String>, activity: impl Into<String>, start_minute: u32, end_minute: u32, progress: f64, status: GanttStatus) -> Self {
        Self { equipment: equipment.into(), activity: activity.into(), start_minute, end_minute, progress, status }
    }
}
#[derive(Properties, Clone, PartialEq)]
pub struct GanttProps {
    pub tasks: Vec<GanttTask>,
    #[prop_or(420)] pub start_minute: u32,
    #[prop_or(1020)] pub end_minute: u32,
    #[prop_or_default] pub now_minute: Option<u32>,
    #[prop_or(1200.0)] pub width: f64,
    #[prop_or(420.0)] pub height: f64,
    #[prop_or(60)] pub tick_minutes: u32,
}
fn time_label(m: u32) -> String { format!("{:02}:{:02}", (m / 60) % 24, m % 60) }
#[function_component(GanttChart)]
pub fn gantt_chart(p: &GanttProps) -> Html {
    let w = p.width.max(620.0);
    let h = p.height.max(180.0 + p.tasks.len() as f64 * 45.0);
    let x0 = (w * 0.31).max(190.0);
    let x1 = w - 24.0;
    let y0 = 75.0;
    let row_h = ((h - y0 - 38.0) / p.tasks.len().max(1) as f64).min(72.0);
    let end = p.end_minute.max(p.start_minute + 1);
    let duration = (end - p.start_minute) as f64;
    let x_at = |m: u32| x0 + (m.saturating_sub(p.start_minute) as f64 / duration) * (x1 - x0);
    let tick = p.tick_minutes.max(1);
    let first = ((p.start_minute as u64 + tick as u64 - 1) / tick as u64) * tick as u64;
    let ticks: Vec<u32> = (first..=end as u64).step_by(tick as usize).map(|v| v as u32).collect();
    html! {
        <svg viewBox={format!("0 0 {w} {h}")} style="display:block;width:100%;height:auto" role="img" aria-label="Equipment maintenance Gantt timeline">
            <text x="14" y="30" font-size="15" font-weight="700" fill="#eaf1ff">{"Equipment Maintenance Timeline"}</text>
            <text x="14" y="61" font-size="11" fill="#9fb6d4">{"Equipment"}</text>
            <text x={(x0*0.39).to_string()} y="61" font-size="11" fill="#9fb6d4">{"Activity"}</text>
            {for ticks.iter().map(|m| {let x=x_at(*m); html! {<g>
                <line x1={x.to_string()} x2={x.to_string()} y1="69" y2={(y0+row_h*p.tasks.len() as f64).to_string()} stroke="#36516c" stroke-dasharray="3 5"/>
                <text x={x.to_string()} y="61" text-anchor="middle" font-size="10" fill="#a9c5e6">{time_label(*m)}</text>
            </g>} })}
            {for p.tasks.iter().enumerate().map(|(i, task)| {
                let y = y0 + i as f64 * row_h;
                let s = task.start_minute.max(p.start_minute).min(end);
                let e = task.end_minute.max(p.start_minute).min(end);
                let bar_x = x_at(s);
                let bar_w = if e > s {x_at(e)-bar_x} else {0.0};
                let progress = if task.progress.is_finite() {task.progress.clamp(0.0,100.0)} else {0.0};
                let color=task.status.color();
                html! {<g>
                    <line x1="8" x2={(w-8.0).to_string()} y1={(y+row_h).to_string()} y2={(y+row_h).to_string()} stroke="#31465e"/>
                    <text x="14" y={(y+row_h*0.55).to_string()} font-size="12" font-weight="600" fill="#edf4ff">{task.equipment.clone()}</text>
                    <text x={(x0*0.39).to_string()} y={(y+row_h*0.55).to_string()} font-size="11" fill="#c8d7ea">{task.activity.clone()}</text>
                    <rect x={bar_x.to_string()} y={(y+row_h*0.23).to_string()} width={bar_w.to_string()} height={(row_h*0.54).to_string()} rx="5" fill={color} fill-opacity="0.25"/>
                    <rect x={bar_x.to_string()} y={(y+row_h*0.23).to_string()} width={(bar_w*progress/100.0).to_string()} height={(row_h*0.54).to_string()} rx="5" fill={color}/>
                    <text x={(bar_x+5.0).to_string()} y={(y+row_h*0.59).to_string()} font-size="10" fill="#ffffff">{if bar_w>85.0 {format!("{progress:.0}%")} else {String::new()}}</text>
                    <title>{format!("{} | {} | {} - {} | {:.0}% | {}",task.equipment,task.activity,time_label(task.start_minute),time_label(task.end_minute),progress,task.status.label())}</title>
                </g>}
            })}
            {if let Some(now)=p.now_minute.filter(|m| *m>=p.start_minute && *m<=end) {
                let x=x_at(now);
                html! {<g><line x1={x.to_string()} x2={x.to_string()} y1="68" y2={(y0+row_h*p.tasks.len() as f64).to_string()} stroke="#f4f7ff" stroke-dasharray="5 5" stroke-width="1.5"/><text x={x.to_string()} y="16" text-anchor="middle" font-size="10" fill="#ffffff">{format!("Now {}",time_label(now))}</text></g>}
            } else {html!{}}}
        </svg>
    }
}
