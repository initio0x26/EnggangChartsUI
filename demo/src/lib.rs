use enggang_chart_ui::{
    build_scatter_with_regression, build_waterfall_chart, charts::combo::CrosshairMode, Chart,
    ChartData, ChartSeries, ChartTheme, ChartType, ChartViewport, ChartViewportOptions,
    ComboOptions, ComboSeries, DashboardChart, GanttChart, GanttStatus, GanttTask, HistogramChart,
    ParetoChart, ParetoItem, RadarChart, RadarSeries, RadialProgressChart, RadialProgressItem,
    SankeyChart, SankeyFlow, ScatterParams, WaterfallInput, WaterfallItem, ZoomComboChart,
};
use yew::prelude::*;

const CSS: &str = r#"
:root{color-scheme:dark;font-family:system-ui,Segoe UI,sans-serif;background:#0b1526;color:#eaf1ff}
body{margin:0}.gallery{width:100%;padding:18px 5px;box-sizing:border-box}
.gallery h1{font-size:26px;margin:0 0 6px}.note{color:#94a9c1;font-size:12px;margin:0 0 20px}
.grid{display:grid;grid-template-columns:repeat(12,minmax(0,1fr));gap:14px;grid-auto-flow:row dense;align-items:stretch}
.panel{grid-column:span 4;background:linear-gradient(145deg,#1c2c43,#142238);border:1px solid #30445f;border-radius:12px;padding:14px;min-width:0;overflow:hidden;box-sizing:border-box}
.panel:hover{border-color:#4b7096}.panel.half{grid-column:span 6}.panel.wide{grid-column:span 8}.panel.third{grid-column:span 4}.panel.full{grid-column:1/-1}
.chart-header{display:flex;flex-wrap:wrap;align-items:center;gap:8px;margin-bottom:12px}
.chart-name{display:inline-flex;align-items:center;padding:5px 10px;background:#123e2b;border:1px solid #22c55e;color:#b9ffd3;border-radius:6px;font-size:13px;font-weight:700}
.chart-type{display:inline-flex;align-items:center;padding:4px 9px;background:#243851;border:1px solid #45627e;color:#a9d5ff;border-radius:6px;font-size:11px;font-weight:600}
.panel svg{max-width:100%;height:auto}.panel.full svg{max-height:380px}
.panel.cycle-demo svg {
    display: block;
    width: 100%;
    height: 340px;
    max-height: none;
}
/* Khusus Loader Productivity */
.panel.loader-demo svg {
    display: block;
    width: 100%;
    height: auto;
    max-height: none;
}
.panel.radial-demo .eng-radial-list {
    display: grid !important;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    justify-items: center;
    align-items: center;
    gap: 24px;
}
/* Gantt Chart */
.panel.gantt-demo .eng-chart-viewport {
    width: 100%;
    max-height: 520px;
}

.panel.gantt-demo .eng-chart-viewport-content {
    min-width: 1500px;
}

.panel.gantt-demo svg {
    display: block;
    width: 100%;
    height: auto;
    max-width: none;
    max-height: none;
}

@media(max-width:1100px){.panel,.panel.third,.panel.wide,.panel.half{grid-column:span 6}.panel.full{grid-column:1/-1}}
@media(max-width:650px){.grid{grid-template-columns:1fr}.panel,.panel.third,.panel.wide,.panel.half,.panel.full{grid-column:1}.panel.cycle-demo svg{height:290px}}
"#;

#[function_component(App)]
fn app() -> Html {
    let data = ChartData::new(
        ["Jan", "Feb", "Mar", "Apr", "May", "Jun"]
            .iter()
            .map(|s| s.to_string())
            .collect(),
        vec![
            ChartSeries::new("Production", vec![25., 43., 54., 73., 68., 89.], "#438fff"),
            ChartSeries::new("Target", vec![12., 24., 34., 43., 57., 69.], "#a875ff"),
        ],
    );
    let circular = ChartData::new(
        vec!["Traffic".into()],
        vec![
            ChartSeries::new("Direct", vec![45.], "#438fff"),
            ChartSeries::new("Social", vec![30.], "#16bf99"),
            ChartSeries::new("Organic", vec![25.], "#ff9b22"),
        ],
    );
    // Sales Analytics already demonstrates Area. Avoid duplicate basic Area panel.
    let kinds = [
        (ChartType::Line, "Line"),
        (ChartType::StepLine, "Step Line"),
        (ChartType::Slope, "Slope"),
        (ChartType::Column, "Column"),
        (ChartType::GroupedColumn, "Grouped Column"),
        (ChartType::StackedColumn, "Stacked Column"),
        (ChartType::StackedArea, "Stacked Area"),
        (ChartType::PercentStackedColumn, "100% Stacked Column"),
        (ChartType::PercentStackedArea, "100% Stacked Area"),
        (ChartType::Bar, "Bar"),
        (ChartType::GroupedBar, "Grouped Bar"),
        (ChartType::StackedBar, "Stacked Bar"),
        (ChartType::Sparkline, "Sparkline"),
    ];
    let theme = ChartTheme::default();
    let waterfall = build_waterfall_chart(
        &WaterfallInput {
            items: vec![
                WaterfallItem {
                    label: "Opening".into(),
                    value: 100.,
                    is_total: true,
                },
                WaterfallItem {
                    label: "Increase".into(),
                    value: 35.,
                    is_total: false,
                },
                WaterfallItem {
                    label: "Decrease".into(),
                    value: -20.,
                    is_total: false,
                },
                WaterfallItem {
                    label: "Closing".into(),
                    value: 115.,
                    is_total: true,
                },
            ],
        },
        "",
        &theme,
    );
    let scatter = build_scatter_with_regression(
        ScatterParams {
            points: vec![
                (1., 2.),
                (2., 2.7),
                (3., 4.1),
                (4., 4.5),
                (5., 6.2),
                (6., 6.8),
            ],
            scatter_name: "Observations".into(),
            trend_name: "Regression".into(),
            scatter_color: "#438fff".into(),
            line_color: "#16bf99".into(),
            x_axis_name: "Input".into(),
            y_axis_name: "Output".into(),
        },
        &theme,
    );
    let combo_labels = (6..18)
        .map(|hour| format!("{hour:02}:00"))
        .collect::<Vec<_>>();
    let mut spot = ComboSeries::bar(
        "Spot Time",
        vec![1.2, 1.1, 1.3, 1.4, 1.2, 1.1, 1.3, 1.4, 1.2, 1.3, 1.1, 1.2],
    );
    spot.stack = Some("Time".into());
    spot.color = Some("#2f7ed8".into());
    let mut loading = ComboSeries::bar(
        "Loading Time",
        vec![1.8, 2., 1.9, 2.1, 2., 1.8, 2.1, 1.9, 2., 2.1, 2., 1.9],
    );
    loading.stack = Some("Time".into());
    loading.color = Some("#29a6ef".into());
    let mut productivity = ComboSeries::line(
        "Productivity",
        vec![
            310., 360., 380., 400., 430., 415., 390., 420., 440., 425., 410., 435.,
        ],
    );
    productivity.y_axis_index = 1;
    productivity.color = Some("#28e5a2".into());
    let mut combo_options = ComboOptions::default();
    combo_options.enable_zoom = true;
    combo_options.enable_pan = true;
    combo_options.min_visible_points = 3;
    combo_options.right_axis = Some(enggang_chart_ui::AxisOptions {
        name: "Productivity".into(),
        unit: "BCM/h".into(),
        min: None,
        max: None,
    });

    let cycle_labels: Vec<String> = (0..24).map(|i| format!("{:02}:00", (i + 6) % 24)).collect();
    let mut cycle_truck = ComboSeries::line(
        "Cycle Time Truck",
        vec![
            22., 22.5, 21.5, 22., 24., 24., 32., 29., 26., 25., 23., 20., 31., 28., 27., 31., 33.,
            32., 27., 52., 32., 27., 28., 35.,
        ],
    );
    cycle_truck.series_type = enggang_chart_ui::SeriesType::Area;
    cycle_truck.color = Some("#ff7a18".into());
    cycle_truck.smooth = true;
    let mut cycle_shovel = ComboSeries::line(
        "Cycle Time Shovel",
        vec![
            5.5, 5., 4.5, 4.5, 3.5, 5.5, 3.5, 4.5, 3.5, 4.5, 3.5, 3.5, 4.5, 6., 6., 5.5, 6.5, 6.5,
            0., 16., 10., 7., 7., 9.,
        ],
    );
    cycle_shovel.color = Some("#30db8b".into());
    let mut cycle_kpi = ComboSeries::line(
        "KPI - Production Shovel (Bcm)",
        vec![
            28000., 40000., 44000., 48000., 49000., 49000., 0., 28000., 41000., 33000., 46000.,
            20000., 18000., 17000., 20000., 19000., 18000., 15000., 0., 13000., 14000., 15000.,
            12000., 9000.,
        ],
    );
    cycle_kpi.color = Some("#ff424e".into());
    cycle_kpi.y_axis_index = 1;
    cycle_kpi.dashed = true;
    let mut cycle_options = ComboOptions::default();
    cycle_options.left_axis = enggang_chart_ui::AxisOptions {
        name: "Minutes".into(),
        unit: String::new(),
        min: Some(0.),
        max: Some(60.),
    };
    cycle_options.right_axis = Some(enggang_chart_ui::AxisOptions {
        name: "BCM".into(),
        unit: String::new(),
        min: Some(0.),
        max: Some(50_000.),
    });
    cycle_options.x_axis_label_rotation = -40;
    cycle_options.enable_zoom = true;
    cycle_options.enable_pan = true;
    cycle_options.min_visible_points = 6;
    cycle_options.left_number_format = enggang_chart_ui::NumberFormat::Integer;
    cycle_options.right_number_format = enggang_chart_ui::NumberFormat::Compact;
    cycle_options.crosshair_mode = CrosshairMode::XY;
    cycle_options.show_floating_axis_labels = true;
    cycle_options.highlight_active_points = true;
    cycle_options.area_fill_opacity = 0.16;

    // ============================================
    // GANTT DEMO: 20 DOWN + 5 READYLINE
    // ============================================

    let mut gantt_tasks: Vec<GanttTask> = Vec::new();

    // 20 unit DOWN
    for i in 1..=20 {
        let start_hour = 6 + ((i - 1) % 5);
        let duration = 2 + ((i - 1) % 4);

        let start = start_hour * 60;
        let end = ((start_hour + duration).min(18)) * 60;

        let progress = ((i * 13) % 90) as f64;

        gantt_tasks.push(GanttTask::new(
            format!("DT-{i:03}"),
            "Breakdown Repair",
            start,
            end,
            progress,
            GanttStatus::Delayed,
        ));
    }

    // 5 unit READYLINE
    for i in 21..=25 {
        let start_hour = 6 + ((i - 21) % 3);
        let end_hour = 16 + ((i - 21) % 3);

        gantt_tasks.push(GanttTask::new(
            format!("DT-{i:03}"),
            "ReadyLine",
            start_hour * 60,
            end_hour * 60,
            100.0,
            GanttStatus::Completed,
        ));
    }

    // Viewport
    let gantt_viewport = ChartViewportOptions {
        max_height_px: 520,
        min_content_width_px: 3200,
        horizontal_scroll: true,
        vertical_scroll: true,
        ..Default::default()
    };

    // Tinggi konten untuk 25 unit
    let gantt_height = 150.0 + gantt_tasks.len() as f64 * 55.0;

    html! {<main class="gallery">
        <style>{CSS}</style>
        <h1>{"Enggang Chart UI"}</h1>
        <p class="note">{"Pure Rust + Yew + SVG · Synthetic demo data"}</p>
        <div class="grid">
            <article class="panel wide"><div class="chart-header"><span class="chart-name">{"Sales Analytics"}</span><span class="chart-type">{"Area"}</span></div>
                <Chart kind={ChartType::Area} data={data.clone()}/></article>
            <article class="panel third"><div class="chart-header"><span class="chart-name">{"Traffic Source"}</span><span class="chart-type">{"Donut"}</span></div>
                <Chart kind={ChartType::Donut} data={circular.clone()}/></article>
            <article class="panel full cycle-demo"><div class="chart-header"><span class="chart-name">{"Cycle Time by Datetime"}</span><span class="chart-type">{"Area / Dual Axis / XY Crosshair"}</span></div>
            <ZoomComboChart
                title={String::new()}
                labels={cycle_labels}
                series={vec![cycle_truck, cycle_shovel, cycle_kpi]}
                options={cycle_options}
                width={1800.0}
                height={350.0}
            />
            </article>
            <article class="panel wide loader-demo">
                <div class="chart-header">
                    <span class="chart-name">{"Loader Productivity"}</span>
                    <span class="chart-type">{"Combo / Zoom & Pan"}</span>
                </div>
                <ZoomComboChart
                    title={String::new()}
                    labels={combo_labels}
                    series={vec![spot,loading,productivity]}
                    options={combo_options}
                    width={1200.0}
                    height={320.0}
                    />
                </article>
            <article class="panel third radial-demo"><div class="chart-header"><span class="chart-name">{"KPI Progress"}</span><span class="chart-type">{"Radial Progress"}</span></div>
                <RadialProgressChart items={vec![
                    RadialProgressItem::new("STEP 1",82.0,"#ec4899"),
                    RadialProgressItem::new("STEP 2",37.0,"#6478d8"),
                    RadialProgressItem::new("STEP 3",58.0,"#f59e0b"),
                    RadialProgressItem::new("STEP 4",18.0,"#22d3ee"),
                ]}
                size={190.0}
                    stroke_width={20.0}
                />
            </article>
            {for kinds.iter().map(|(kind,name)|html!{
                <article class="panel third">
                <div class="chart-header">
                    <span class="chart-name">{*name}</span>
                    <span class="chart-type">{format!("{:?}",kind)}</span>
                </div>
                <Chart kind={*kind} data={data.clone()}/>
            </article>})}
            <article class="panel third">
                <div class="chart-header">
                    <span class="chart-name">{"Pie Distribution"}</span>
                    <span class="chart-type">{"Pie"}</span>
                </div>
                <Chart kind={ChartType::Pie} data={circular}/>
            </article>
            <article class="panel third">
                <div class="chart-header">
                    <span class="chart-name">{"Equipment KPI Radar"}</span>
                    <span class="chart-type">{"Radar / Spider"}</span>
                </div>

                <RadarChart
                    axes={vec![
                        "Availability".into(),
                        "Utilization".into(),
                        "Production".into(),
                        "Safety".into(),
                        "Efficiency".into(),
                    ]}
                    series={vec![
                        RadarSeries::new(
                            "Shovel A",
                            vec![92., 78., 88., 96., 83.],
                            "#438fff",
                        ),
                        RadarSeries::new(
                            "Shovel B",
                            vec![85., 90., 76., 92., 89.],
                            "#22c55e",
                        ),
                    ]}
                    max_value={100.0}
                    fill_opacity={0.22}
                />
            </article>
            <article class="panel half"><div class="chart-header"><span class="chart-name">{"Waterfall: Total and Changes"}</span><span class="chart-type">{"Waterfall"}</span></div>
                <DashboardChart definition={waterfall} width={720.0} height={340.0}/></article>
            <article class="panel half"><div class="chart-header"><span class="chart-name">{"Scatter with Regression"}</span><span class="chart-type">{"Scatter Regression"}</span></div>
                <DashboardChart definition={scatter} width={720.0} height={340.0}/>
            </article>
            <article class="panel full">
                <div class="chart-header"><span class="chart-name">{"Material Flow"}</span><span class="chart-type">{"Sankey"}</span></div>
                <SankeyChart flows={vec![
                    SankeyFlow::new("Pit A", "Crusher", 420.0),
                    SankeyFlow::new("Pit A", "Dump", 110.0),
                    SankeyFlow::new("Pit B", "Crusher", 280.0),
                    SankeyFlow::new("Pit B", "Dump", 190.0),
                ]} width={1200.0} height={360.0}/>
            </article>
            <article class="panel half">
                <div class="chart-header"><span class="chart-name">{"Payload Distribution"}</span><span class="chart-type">{"Histogram"}</span></div>
                <HistogramChart values={vec![78., 82., 85., 85., 87., 88., 90., 91., 92., 92., 94., 96., 98., 99., 101.]} bins={7}/>
            </article>
            <article class="panel half">
                <div class="chart-header"><span class="chart-name">{"Delay & Breakdown"}</span><span class="chart-type">{"Pareto"}</span></div>
                <ParetoChart items={vec![
                    ParetoItem::new("Waiting", 180.0),
                    ParetoItem::new("Breakdown", 110.0),
                    ParetoItem::new("Refuel", 65.0),
                    ParetoItem::new("Weather", 35.0),
                ]}/>
            </article>
            <article class="panel full gantt-demo">
                <div class="chart-header">
                    <span class="chart-name">
                        {"Equipment Status Timeline"}
                    </span>
                    <span class="chart-type">
                        {"Gantt / 25 Units / Scroll"}
                    </span>
                </div>

                <ChartViewport options={gantt_viewport}>
                    <GanttChart
                        tasks={gantt_tasks}
                        start_minute={360}
                        end_minute={3240}
                        now_minute={Some(630)}
                        width={3200.0}
                        height={gantt_height}
                        tick_minutes={120}
                    />
                </ChartViewport>
            </article>
        </div>
    </main>}
}

#[wasm_bindgen::prelude::wasm_bindgen(start)]
pub fn start() {
    yew::Renderer::<App>::new().render();
}
