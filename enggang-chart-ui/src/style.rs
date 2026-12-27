use yew::prelude::*;
pub const CHART_CSS:&str=r#"
.eng-chart{width:100%;min-width:0;color:#eaf1ff;font-family:system-ui,Segoe UI,sans-serif}
.eng-chart h3{font-size:15px;margin:0 0 8px}.eng-chart svg{width:100%;height:auto;display:block}
.eng-chart-legend{display:flex;justify-content:center;flex-wrap:wrap;gap:12px;color:#a7b8d0;font-size:11px;margin:7px 0}
.eng-chart-legend i{display:inline-block;width:9px;height:9px;border-radius:50%;margin-right:5px}
.eng-chart .ec-bar:hover,.eng-chart .ec-slice:hover{filter:brightness(1.18)}
.eng-chart-empty{padding:30px;color:#9fb0c7;text-align:center}

.ec-chart-wrap{width:100%;min-width:0;color:#e8f0fb;font-family:system-ui,Segoe UI,sans-serif}
.ec-chart-wrap h3{margin:0 0 8px;font-size:15px}.ec-chart{display:block;width:100%;height:auto}
.ec-legend{display:flex;flex-wrap:wrap;justify-content:center;gap:12px;color:#a7b7cc;font-size:12px}
.ec-legend span{display:flex;align-items:center;gap:6px}.ec-legend i{display:inline-block;width:9px;height:9px;border-radius:50%}
.ec-empty{min-height:150px;display:grid;place-items:center;color:#91a3b9}
"#;
#[function_component(ChartStyles)]
pub fn chart_styles() -> Html { html! { <style>{CHART_CSS}</style> } }

pub const COMBO_CSS: &str = r#"
.eng-combo{color:#e8f1ff;font-family:system-ui,Segoe UI,sans-serif;min-width:0;width:100%}
.eng-combo h3{font-size:15px;margin:0 0 10px}.eng-combo svg{width:100%;height:auto;display:block}
.eng-combo-legend{display:flex;flex-wrap:wrap;gap:8px 15px;justify-content:center;font-size:11px;color:#a7bad0;margin-top:8px}
.eng-combo-legend i{display:inline-block;width:10px;height:10px;border-radius:3px;margin-right:5px}
.eng-combo .bar{transition:opacity .18s,filter .18s}.eng-combo .bar:hover{filter:brightness(1.2)}
.eng-combo .trend{filter:drop-shadow(0 0 3px #5296ff55)}
.eng-combo { position: relative;}
.eng-combo-tooltip {
    position: absolute;
    top: 44px;
    z-index: 20;
    min-width: 185px;
    max-width: min(280px, 90%);
    padding: 12px 14px;
    background: rgba(15, 23, 42, 0.96);
    border: 1px solid #334155;
    border-radius: 9px;
    box-shadow: 0 12px 30px rgba(0, 0, 0, 0.35);
    color: #e2e8f0;
    font-size: 12px;
    pointer-events: none;
}
.eng-combo-tooltip-title {
    font-weight: 700;
    margin-bottom: 10px;
    padding-bottom: 7px;
    border-bottom: 1px solid #334155;
}
.eng-combo-tooltip-row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 16px;
    margin: 6px 0;
}
.eng-combo-tooltip-name {
    display: flex;
    align-items: center;
    gap: 7px;
}
.eng-combo-tooltip-dot {
    width: 8px;
    height: 8px;
    border-radius: 50%;
    flex-shrink: 0;
}
.eng-combo-tooltip-value {
    font-weight: 600;
    white-space: nowrap;
}
/* Interactive Legend */
.eng-combo-legend-button {
    appearance: none;
    background: transparent;
    border: none;
    box-shadow: none;
    outline: none;
    color: #a7bad0;
    font: inherit;
    display: inline-flex;
    align-items: center;
    gap: 5px;
    padding: 4px 6px;
    border-radius: 5px;
    cursor: pointer;
}
.eng-combo-legend-button:hover {
    color: #ffffff;
}
.eng-combo-legend-button:focus-visible {
    outline: 2px solid #77b8ff;
    outline-offset: 2px;
}
.eng-combo-legend-button[aria-pressed="false"] {
    opacity: 0.38;
}
.eng-combo-legend-button:disabled {
    cursor: not-allowed;
    opacity: 0.25;
}
"#;
pub const ZOOM_CSS: &str = r#".eng-zoom-wrapper{width:100%;min-width:0;user-select:none}.eng-zoom-toolbar{display:flex;justify-content:flex-end;align-items:center;gap:10px;font:12px system-ui;color:#a7bad0;margin-bottom:5px}.eng-zoom-toolbar button{border:1px solid #37506b;border-radius:6px;padding:4px 9px;background:#1b2c43;color:#dceaff;cursor:pointer}.eng-zoom-toolbar button:focus-visible{outline:2px solid #77b8ff}"#;
