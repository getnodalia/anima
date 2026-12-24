// SPDX-License-Identifier: MIT OR Apache-2.0
//! The AI assistant in the window: the suite's shared chat (`nodalia-assistant`, from
//! nodalia-design `packages/assistant`) working through the tools of Ánima's MCP server
//! (`anima_cli::mcp`), on the movie that is on screen.
//!
//! The component draws the header's button, the panel and the Preferences section, keeps the
//! person's provider, model and key, and runs the loop with the model. The same tools answer the
//! person's own agents over `anima --mcp` when they allowed it in Preferences.
//!
//! What the model may do is narrower than what the command line offers: it draws and animates in
//! the open movie and looks at it, and never reads or writes files, exports, publishes, runs
//! plug-ins or macros, or changes the person's preferences and presets. Every command is one undo
//! step, and a command that would lose unsaved work is refused.
//!
//! Desktop only: a browser build has no keychain and no sockets.

use std::sync::Arc;

use egui::Context;
use nodalia_assistant::{Assistant, Host, Image, Lang, ToolOutput, ToolSpec};
use serde_json::{Value, json};

use crate::app::App;
use crate::remote::Live;
use anima_cli::mcp;

/// Command families that leave the movie: files, the desktop, publishing, preferences,
/// plug-ins, macros (which run other commands) and the test-movie window.
const REFUSED: &[&str] = &["file.", "desktop.", "publish.", "prefs.", "plugin.", "macro.", "control."];
const REFUSED_COMMANDS: &[&str] = &[
    // The history and the clipboard are the person's.
    "edit.undo",
    "edit.redo",
    "edit.cut",
    "edit.copy",
    "edit.paste",
    "edit.paste_in_place",
    // Presets are the person's, and imports and exports are files.
    "brush.preset_save",
    "brush.preset_rename",
    "brush.preset_delete",
    "brush.preset_export",
    "brush.preset_import",
    "filter.preset_save",
    "filter.preset_rename",
    "filter.preset_delete",
    "filter.preset_hide",
    "filter.preset_export",
    "filter.preset_import",
    "swatch.import",
    "swatch.export",
];
/// The one command of a refused family the assistant needs: a new movie to draw in. It runs
/// without `confirm`, so it never discards unsaved work.
const ALLOWED_COMMANDS: &[&str] = &["file.new"];

// i18n-exempt: the model's instructions, in English as the MCP server's are.
const GUIDE: &str = "You draw and animate in Ánima, a 2D animation app with a stage, layers, a timeline and a \
symbol library. Find commands with anima_commands (words such as \"tween\", \"layer\", \"symbol\", \"text\") and run \
them with anima_run, or anima_run_script for several in a row. Draw shapes with draw.*, turn artwork you want to \
move into symbols with modify.convert_to_symbol, and animate with keyframes and tweens (timeline.insert_keyframe, \
timeline.create_motion_tween). Name layers and symbols, keep the palette consistent, and check frames with \
anima_render before you say it is done. You cannot open, save, export or publish files; the person does that.";

/// The window's assistant. It is made on the first frame after [`App::enable_assistant`]:
/// making one reads the person's saved choices and asks the keychain, which tests, snapshots and
/// other hosts must not do.
#[derive(Default)]
pub struct Runtime {
    wanted: bool,
    assistant: Option<Assistant>,
}

/// The assistant's hands: the window's session, run as the person's own commands are.
pub struct Hands<'a> {
    app: &'a mut App,
    lang: Lang,
}

/// Why `command` may not run, if it may not.
fn refusal(command: &str) -> Option<String> {
    let refused = !ALLOWED_COMMANDS.contains(&command) && (REFUSED_COMMANDS.contains(&command) || REFUSED.iter().any(|p| command.starts_with(p)));
    // i18n-exempt: read by the model, as the MCP server's other errors are.
    refused.then(|| format!("`{command}` is not available to the assistant: it works on the open movie only"))
}

/// `step` as it may run: refused commands are stopped, and `file.new` loses its `confirm`.
fn checked(step: &Value) -> Result<Value, String> {
    let command = step.get("command").and_then(Value::as_str).unwrap_or("");
    if let Some(why) = refusal(command) {
        return Err(why);
    }
    let mut step = step.clone();
    if command == "file.new"
        && let Some(params) = step.get_mut("params").and_then(Value::as_object_mut)
    {
        params.remove("confirm");
    }
    Ok(step)
}

/// The MCP server's tools in the assistant's shape.
fn specs() -> Vec<ToolSpec> {
    let Value::Array(tools) = mcp::tools() else { return Vec::new() };
    tools
        .into_iter()
        .filter_map(|t| {
            let name = t.get("name").and_then(Value::as_str)?.to_string();
            let description = t.get("description").and_then(Value::as_str)?.to_string();
            let schema = t.get("inputSchema")?.clone();
            let read_only = t.pointer("/annotations/readOnlyHint").and_then(Value::as_bool).unwrap_or(false);
            let visual = name == "anima_render";
            Some(ToolSpec { name, description, schema, read_only, visual })
        })
        .collect()
}

impl Hands<'_> {
    /// Runs one of the MCP server's tools on the window: its result, or the message to hand the
    /// model.
    fn shared(&mut self, tool: &str, input: &Value) -> Result<Value, String> {
        let input = match tool {
            "anima_run" => checked(input)?,
            "anima_run_script" => {
                // i18n-exempt: an error for the model, in English as the MCP server's are.
                let steps = input.get("steps").and_then(Value::as_array).ok_or("\"steps\" must be an array")?;
                // All checked first: a refused step stops the script before anything runs.
                let steps = steps.iter().map(checked).collect::<Result<Vec<_>, _>>()?;
                json!({"steps": steps})
            }
            _ => input.clone(),
        };
        if mcp::tool_changes_document(tool) && self.app.s.in_gesture() {
            // A typed property change still open: it becomes its own undo step first.
            self.app.s.end_gesture();
        }
        let result = mcp::call_tool(&mut Live(self.app), tool, &input)?;
        if result.get("isError").and_then(Value::as_bool) == Some(true) {
            // i18n-exempt: an error for the model, in English as the MCP server's are.
            let text = result.pointer("/content/0/text").and_then(Value::as_str).unwrap_or("the tool failed");
            return Err(text.to_string());
        }
        Ok(result)
    }

    /// A text result as the value it holds, the command list without what is refused.
    fn answer(tool: &str, result: &Value) -> Value {
        let text = result.pointer("/content/0/text").and_then(Value::as_str).unwrap_or("");
        let mut value: Value = serde_json::from_str(text).unwrap_or_else(|_| Value::String(text.into()));
        if tool == "anima_commands"
            && let Some(list) = value.as_array_mut()
        {
            list.retain(|c| c.get("id").and_then(Value::as_str).is_none_or(|id| refusal(id).is_none()));
        }
        value
    }
}

impl Host for Hands<'_> {
    fn app_name(&self) -> &str {
        "Ánima"
    }

    fn guide(&self) -> String {
        GUIDE.into()
    }

    fn context(&mut self) -> Result<Value, String> {
        Ok(json!({"document": self.app.s.info()}))
    }

    fn tools(&self) -> Vec<ToolSpec> {
        specs()
    }

    fn call(&mut self, tool: &str, input: &Value) -> Result<Value, String> {
        let result = self.shared(tool, input)?;
        Ok(Self::answer(tool, &result))
    }

    fn call_rich(&mut self, tool: &str, input: &Value) -> Result<ToolOutput, String> {
        if tool != "anima_render" {
            return Host::call(self, tool, input).map(ToolOutput::from);
        }
        let result = self.shared(tool, input)?;
        // i18n-exempt: an error for the model, in English as the MCP server's are.
        let data = result.pointer("/content/0/data").and_then(Value::as_str).ok_or("no picture was drawn")?;
        let png = anima_doc::base64_decode(data).ok_or("the picture could not be read")?;
        let caption = result.pointer("/content/1/text").and_then(Value::as_str).unwrap_or_default();
        let mut out = ToolOutput::from(json!({"shown": caption}));
        out.images.push(Image::png(&png));
        Ok(out)
    }

    fn describe(&self, tool: &str, input: &Value) -> Option<String> {
        let es = self.lang == Lang::Spanish;
        let command = input.get("command").and_then(Value::as_str).unwrap_or("");
        Some(match tool {
            // i18n-exempt: the assistant's card follows the assistant's own language.
            "anima_commands" => if es { "Buscar órdenes" } else { "Look up commands" }.into(), // i18n-exempt: the assistant's own language
            "anima_run" if es => format!("Ejecutar {command}"),                                // i18n-exempt: the assistant's own language
            "anima_run" => format!("Run {command}"),                                           // i18n-exempt: the assistant's own language
            "anima_run_script" => if es { "Hacer varios cambios" } else { "Make several changes" }.into(), // i18n-exempt: the assistant's own language
            "anima_document" => if es { "Leer la película" } else { "Read the movie" }.into(), // i18n-exempt: the assistant's own language
            "anima_render" => if es { "Mirar un fotograma" } else { "Look at a frame" }.into(), // i18n-exempt: the assistant's own language
            _ => return None,
        })
    }

    fn suggestions(&self, lang: Lang) -> Vec<String> {
        // i18n-exempt: the chat's suggestions follow the assistant's own language.
        let all: [&str; 4] = match lang {
            Lang::Spanish => [
                "Anima una pelota que rebota",                   // i18n-exempt: the assistant's own language
                "Dibuja un paisaje con un sol que amanece",      // i18n-exempt: the assistant's own language
                "Haz un título que entra deslizándose",          // i18n-exempt: the assistant's own language
                "Revisa la animación y suaviza los movimientos", // i18n-exempt: the assistant's own language
            ],
            Lang::English => [
                "Animate a bouncing ball",                   // i18n-exempt: the assistant's own language
                "Draw a landscape with a rising sun",        // i18n-exempt: the assistant's own language
                "Make a title that slides in",               // i18n-exempt: the assistant's own language
                "Check the animation and smooth the motion", // i18n-exempt: the assistant's own language
            ],
        };
        all.iter().map(ToString::to_string).collect()
    }

    fn undo_depth(&mut self) -> usize {
        self.app.s.history().undo_len()
    }

    fn undo(&mut self, steps: usize) -> Result<(), String> {
        for _ in 0..steps {
            if self.undo_depth() == 0 {
                // i18n-exempt: an error for the model, in English as the MCP server's are.
                return Err("the undo history does not go back that far".into());
            }
            self.app.s.execute("edit.undo", &json!({})).map_err(|e| e.to_string())?;
        }
        Ok(())
    }
}

impl App {
    /// Turn on the assistant (the desktop app does).
    pub fn enable_assistant(&mut self) {
        self.assistant.wanted = true;
    }

    /// Use this assistant instead of one with the person's saved choices.
    #[cfg(test)]
    pub fn set_assistant(&mut self, assistant: Assistant) {
        self.assistant.assistant = Some(assistant);
    }

    /// Whether the window offers the chat: the person did not turn it off.
    pub(crate) fn assistant_offered(&self) -> bool {
        self.assistant.assistant.as_ref().is_some_and(|a| a.settings.enabled)
    }

    /// Runs `f` with the assistant and its hands on the app. The assistant lives in the app and its
    /// host borrows the app, so it is taken out for the duration.
    pub(crate) fn with_assistant<R>(&mut self, f: impl FnOnce(&mut Assistant, &mut Hands) -> R) -> Option<R> {
        let mut assistant = self.assistant.assistant.take()?;
        let lang = assistant_lang();
        assistant.lang = lang;
        let mut hands = Hands { app: self, lang };
        let result = f(&mut assistant, &mut hands);
        self.assistant.assistant = Some(assistant);
        Some(result)
    }

    /// Once a frame: makes the assistant when it is wanted, runs the model's pending tool calls,
    /// moves its answer along and answers the person's own agents. It waits while a drag or a
    /// plug-in dialog is changing the movie, so a tool call never lands in the middle of the
    /// person's own edit.
    pub(crate) fn tick_assistant(&mut self, ctx: &Context) {
        if self.assistant.wanted && self.assistant.assistant.is_none() {
            let wake = {
                let ctx = ctx.clone();
                Arc::new(move || {
                    ctx.request_repaint();
                    ctx.send_viewport_cmd(egui::ViewportCommand::RequestPaintWhileHidden);
                })
            };
            self.assistant.assistant = Some(Assistant::for_app("anima", wake).reachable_as("anima", env!("CARGO_PKG_VERSION")));
        }
        let busy = crate::remote::person_is_dragging(self, ctx) || ctx.input(|i| i.pointer.any_down());
        if !busy && self.with_assistant(|a, hands| a.poll(hands)).unwrap_or(false) {
            ctx.request_repaint();
        }
    }

    /// The header's button, which opens and closes the chat.
    pub(crate) fn assistant_button(&mut self, ui: &mut egui::Ui, side: f32) {
        let look = look();
        let lang = assistant_lang();
        let Some(a) = self.assistant.assistant.as_mut() else { return };
        a.lang = lang;
        let label = name();
        nodalia_assistant::ui::button_sized(ui, &look, a, side).on_hover_text(label);
    }

    /// The chat, docked at the window's right edge, outside the panels.
    pub(crate) fn assistant_panel(&mut self, ui: &mut egui::Ui) {
        if !self.assistant_offered() || !self.assistant.assistant.as_ref().is_some_and(|a| a.open) {
            return;
        }
        let look = look();
        let width = nodalia_assistant::ui::PANEL_WIDTH.min((ui.available_width() * 0.45).max(280.0));
        let panel = egui::Panel::right("assistant_panel")
            .resizable(false)
            .exact_size(width)
            .show_separator_line(false)
            // The window's colour shows around the chat's card.
            .frame(egui::Frame::NONE.fill(crate::theme::T.chrome));
        let outcome = panel.show(ui, |ui| self.with_assistant(|a, hands| nodalia_assistant::ui::panel(ui, &look, a, hands))).inner;
        if outcome.is_some_and(|o| o.open_preferences) {
            self.show_prefs = true;
        }
    }
}

/// The interface language, as the assistant's own strings have it.
pub(crate) fn assistant_lang() -> Lang {
    Lang::from_code(crate::i18n::code())
}

/// "Assistant", in the interface language. The component speaks Spanish itself, so Spanish does
/// not wait for Ánima's catalog to have the row.
pub(crate) fn name() -> String {
    match assistant_lang() {
        Lang::Spanish => Lang::Spanish.t("Assistant").to_string(), // i18n-exempt: the same words in every language
        Lang::English => tr!("Assistant").to_string(),
    }
}

/// The Assistant section of Preferences. Its choices are the suite's, kept as they are made.
pub(crate) fn preferences(runtime: &mut Runtime, ui: &mut egui::Ui) {
    let look = look();
    if let Some(a) = runtime.assistant.as_mut() {
        a.lang = assistant_lang();
        nodalia_assistant::ui::preferences_page(ui, &look, a, "Ánima");
    }
}

/// Ánima's colours and faces, in the shape the suite's components take.
fn look() -> nodalia_theme::office::Look {
    let suite = crate::theme::creator();
    nodalia_theme::office::Look::new(suite.palette).with_bold(suite.strong)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn app() -> App {
        let ctx = Context::default();
        let mut app = App::with_context(&ctx, anima_engine::Session::default(), Some(std::path::PathBuf::from("unused.png")));
        app.set_assistant(Assistant::with_settings(Default::default(), Arc::new(|| {})));
        app
    }

    #[test]
    fn a_tool_draws_looks_and_undoes_in_one_step() {
        let mut app = app();
        let made = app.with_assistant(|_, hands| {
            let before = hands.undo_depth();
            Host::call(hands, "anima_run", &json!({"command": "draw.rect", "params": {"x": 10, "y": 10, "w": 40, "h": 30, "fill": "#ff8800"}}))?;
            assert_eq!(hands.undo_depth(), before + 1);
            let shown = hands.call_rich("anima_render", &json!({"scale": 0.25}))?;
            assert_eq!(shown.images.len(), 1);
            hands.undo(1)?;
            assert_eq!(hands.undo_depth(), before);
            Ok::<_, String>(())
        });
        made.expect("an assistant").expect("the tools run");
        assert!(app.start.is_none(), "a change shows the movie");
    }

    #[test]
    fn files_publishing_preferences_and_unsaved_work_are_safe() {
        let mut app = app();
        app.with_assistant(|_, hands| {
            Host::call(hands, "anima_run", &json!({"command": "draw.rect", "params": {"x": 1, "y": 1, "w": 5, "h": 5}})).expect("a shape");
            let path = std::env::temp_dir().join("anima-assistant-should-not-exist.svg");
            let _ = std::fs::remove_file(&path);
            for call in [
                json!({"command": "file.save", "params": {"path": path}}),
                json!({"command": "file.export_svg", "params": {"path": path, "confirm": true}}),
                json!({"command": "macro.run", "params": {"name": "x"}}),
                json!({"command": "plugin.list"}),
                json!({"command": "prefs.recent_clear"}),
                json!({"command": "edit.undo"}),
                json!({"command": "swatch.export", "params": {"path": path}}),
            ] {
                let got = Host::call(hands, "anima_run", &call);
                assert!(got.as_ref().is_err_and(|e| e.contains("not available")), "{call}: {got:?}");
            }
            // A refused step stops the whole script before it runs.
            let before = hands.undo_depth();
            let script = json!({"steps": [{"command": "draw.rect", "params": {"x": 1, "y": 1, "w": 2, "h": 2}}, {"command": "file.open"}]});
            assert!(Host::call(hands, "anima_run_script", &script).is_err());
            assert_eq!(hands.undo_depth(), before);
            // Unsaved work is never discarded, even asked with confirm.
            let new = Host::call(hands, "anima_run", &json!({"command": "file.new", "params": {"confirm": true}}));
            assert!(new.is_err(), "{new:?}");
            assert!(!path.exists());
        });
    }

    #[test]
    fn the_command_list_leaves_out_what_is_refused() {
        let mut app = app();
        let list = app.with_assistant(|_, hands| Host::call(hands, "anima_commands", &json!({}))).expect("tools").expect("a list");
        let ids: Vec<&str> = list.as_array().expect("an array").iter().filter_map(|c| c["id"].as_str()).collect();
        assert!(ids.contains(&"draw.rect") && ids.contains(&"file.new"), "{ids:?}");
        assert!(!ids.iter().any(|id| refusal(id).is_some()), "{ids:?}");
        // Every refused command still exists: a rename would silently lift its refusal.
        let all: Vec<&str> = anima_engine::commands().iter().map(|c| c.id).collect();
        for id in REFUSED_COMMANDS.iter().chain(ALLOWED_COMMANDS) {
            assert!(all.contains(id), "{id} is not a command");
        }
    }
}
