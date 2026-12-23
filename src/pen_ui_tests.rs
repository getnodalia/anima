//! Drawing with the pen of a tablet, through whole headless frames: every point it reports, with
//! its pressure and tilt, from the press on, and the eraser end.

use crate::app::{App, Drag, Tool};
use anima_engine::Session;
use anima_engine::doc::sample;
use egui::{Event, Modifiers, Pen, PenTool, PointerButton, Pos2, Rect, pos2, vec2};

fn frame(ctx: &egui::Context, app: &mut App, events: Vec<Event>) {
    let input = egui::RawInput { events, screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1600.0, 940.0))), ..Default::default() };
    let mut out = ctx.run_ui(input, |ui| app.frame(ui));
    out.textures_delta.clear();
}

fn app(tool: Tool) -> (egui::Context, App, Pos2) {
    let ctx = egui::Context::default();
    let mut app = App::with_context(&ctx, Session::new(sample::demo()), Some(std::path::PathBuf::from("unused.png")));
    app.tool = tool;
    for _ in 0..3 {
        frame(&ctx, &mut app, vec![]);
    }
    let start = app.drop.stage.expect("the stage drew").canvas.center() - vec2(150.0, 0.0);
    (ctx, app, start)
}

fn pen(tool: PenTool, pressure: f32) -> Event {
    Event::Pen(Some(Pen { tool, in_contact: pressure > 0.0, pressure: Some(pressure), tilt: Some(vec2(30.0, 0.0)), ..Default::default() }))
}

fn button(pos: Pos2, pressed: bool) -> Event {
    Event::PointerButton { pos, button: PointerButton::Primary, pressed, modifiers: Modifiers::NONE }
}

/// Presses at `from` and moves 100 points to the right in five frames of ten reports each.
fn draw(ctx: &egui::Context, app: &mut App, tool: PenTool, from: Pos2) {
    frame(ctx, app, vec![pen(tool, 0.0), Event::PointerMoved(from)]);
    frame(ctx, app, vec![pen(tool, 0.01), button(from, true)]);
    for f in 0..5 {
        let report = |k: i32| {
            let x = (f * 10 + k) as f32;
            [pen(tool, x / 50.0), Event::PointerMoved(pos2(from.x + x * 2.0, from.y))]
        };
        frame(ctx, app, (1..=10).flat_map(report).collect());
    }
}

#[test]
fn the_brush_takes_every_report_of_the_pen() {
    let (ctx, mut app, from) = app(Tool::Brush);
    draw(&ctx, &mut app, PenTool::Tip, from);
    assert_eq!(app.drag, Drag::Brush);
    // The press and the fifty reports after it, those before it was known to be a drag included.
    assert_eq!(app.brush_samples.len(), 51, "{:?}", app.brush_samples);
    let pressures: Vec<f32> = app.brush_samples.iter().map(|(_, p)| p.unwrap()).collect();
    assert!((pressures[0] - 0.01).abs() < 1e-3, "it starts as light as the pen touched: {}", pressures[0]);
    assert!(pressures.windows(2).all(|w| w[0] <= w[1]), "each with its own pressure: {pressures:?}");
    assert!((pressures[25] - 0.5).abs() < 1e-3, "{}", pressures[25]);
    let tilt = app.brush_tilts[25].expect("the pen leans");
    assert!((tilt.altitude - 60.0).abs() < 0.1 && tilt.azimuth.abs() < 0.1, "{tilt:?}");
    assert!(app.pen_tilt_seen);

    // The pen lifts with no pressure left: that is not a point of the stroke.
    let undo = app.s.can_undo();
    let end = from + vec2(100.0, 0.0);
    frame(&ctx, &mut app, vec![pen(PenTool::Tip, 0.0), button(end, false)]);
    assert!(app.brush_samples.is_empty() && app.drag == Drag::None);
    assert!(!undo && app.s.can_undo(), "one stroke");
}

#[test]
fn the_pencil_and_a_mouse_take_every_report_too() {
    let (ctx, mut app, from) = app(Tool::Pencil);
    frame(&ctx, &mut app, vec![Event::PointerMoved(from)]);
    frame(&ctx, &mut app, vec![button(from, true)]);
    for f in 0..5 {
        frame(&ctx, &mut app, (1..=10).map(|k| Event::PointerMoved(from + vec2((f * 10 + k) as f32 * 2.0, 0.0))).collect());
    }
    assert_eq!(app.pencil.len(), 51);
}

#[test]
fn the_eraser_end_takes_the_eraser_and_gives_the_tool_back() {
    let (ctx, mut app, from) = app(Tool::Brush);
    draw(&ctx, &mut app, PenTool::Eraser, from);
    assert_eq!((app.tool, app.drag), (Tool::Eraser, Drag::Eraser));
    assert_eq!(app.brush_samples.len(), 51);
    // Turned round in the middle of nothing, the brush is back; a drag is never cut short.
    frame(&ctx, &mut app, vec![pen(PenTool::Eraser, 0.0), button(from + vec2(100.0, 0.0), false)]);
    assert_eq!(app.tool, Tool::Eraser);
    frame(&ctx, &mut app, vec![pen(PenTool::Tip, 0.0), Event::PointerMoved(from)]);
    assert_eq!(app.tool, Tool::Brush);
    // A tool picked meanwhile stays.
    frame(&ctx, &mut app, vec![pen(PenTool::Eraser, 0.0), Event::PointerMoved(from)]);
    app.tool = Tool::Select;
    frame(&ctx, &mut app, vec![Event::Pen(None), Event::PointerMoved(from)]);
    assert_eq!(app.tool, Tool::Select);
}
