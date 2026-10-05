use urushi::{Align, Color, TextStyle, View};
use urushi_tui_app::{
    Application, Effect, Input, KeyCode, KeyKind, Modifiers, Runtime, Subscription,
};

use crate::model::SearchHit;
use crate::operation::ReadSession;
use crate::terminal_text::safe;

const RESULT_ROWS: usize = 10;

/// Runs the full-screen Urushi notebook browser.
///
/// # Errors
///
/// Returns an error when the terminal runtime cannot start, draw, receive
/// events, or restore the terminal session.
pub fn run(session: ReadSession, initial_query: String) -> Result<(), urushi_tui_app::Error> {
    Runtime::new(Browser {
        session,
        initial_query,
    })
    .keyboard_enhancement(None)
    .run()?;
    Ok(())
}

struct Browser {
    session: ReadSession,
    initial_query: String,
}

struct Model {
    query: String,
    hits: Vec<SearchHit>,
    selected: usize,
}

enum Message {
    Input(Input),
}

impl Application for Browser {
    type Model = Model;
    type Message = Message;

    fn init(&self) -> (Self::Model, Effect<Self::Message>) {
        (
            Model {
                query: self.initial_query.clone(),
                hits: self.session.search(&self.initial_query),
                selected: 0,
            },
            Effect::none(),
        )
    }

    fn update(&self, model: &mut Self::Model, message: Self::Message) -> Effect<Self::Message> {
        let Message::Input(input) = message;
        match input {
            Input::Key(key) if key.kind != KeyKind::Release => match key.code {
                KeyCode::Escape | KeyCode::Char('q')
                    if key.code == KeyCode::Escape
                        || key.modifiers.contains(Modifiers::CONTROL) =>
                {
                    return Effect::shutdown();
                }
                KeyCode::Char('c') if key.modifiers.contains(Modifiers::CONTROL) => {
                    return Effect::shutdown();
                }
                KeyCode::Up => model.selected = model.selected.saturating_sub(1),
                KeyCode::Down => {
                    model.selected = (model.selected + 1).min(model.hits.len().saturating_sub(1));
                }
                KeyCode::Backspace => {
                    model.query.pop();
                    refresh(self, model);
                }
                KeyCode::Char(character)
                    if !key.modifiers.contains(Modifiers::CONTROL)
                        && !key.modifiers.contains(Modifiers::ALT) =>
                {
                    model.query.push(character);
                    refresh(self, model);
                }
                _ => {}
            },
            Input::Paste(text) => {
                model.query.push_str(&text);
                refresh(self, model);
            }
            _ => {}
        }
        Effect::none()
    }

    fn view(&self, model: &Self::Model) -> View {
        let accent = TextStyle::new().foreground(Color::BRIGHT_CYAN).bold();
        let selected = TextStyle::new()
            .foreground(Color::BLACK)
            .background(Color::BRIGHT_CYAN)
            .bold();
        let muted = TextStyle::new().foreground(Color::BRIGHT_BLACK);
        let mut rows = vec![
            View::text("llm-wiki", accent.clone()),
            View::text(safe(&format!("Search: {}▏", model.query)), TextStyle::new()),
            View::text(
                format!(
                    "{} result(s) · ↑/↓ select · Esc/Ctrl-C quit",
                    model.hits.len()
                ),
                muted.clone(),
            ),
        ];
        let start = visible_start(model.selected);
        for (index, hit) in model.hits.iter().enumerate().skip(start).take(RESULT_ROWS) {
            let marker = if index == model.selected { "›" } else { " " };
            rows.push(View::text(
                safe(&format!("{marker} {}  {}", hit.title, hit.path.display())),
                if index == model.selected {
                    selected.clone()
                } else {
                    TextStyle::new()
                },
            ));
        }
        rows.push(View::text("Preview", accent));
        rows.push(View::text(safe(&self.preview(model)), TextStyle::new()));
        View::column(Align::Left, rows)
    }

    fn subscriptions(&self, _model: &Self::Model) -> Subscription<Self::Message> {
        Subscription::input(Message::Input)
    }
}

impl Browser {
    fn preview(&self, model: &Model) -> String {
        let Some(hit) = model.hits.get(model.selected) else {
            return "No matching notes".to_owned();
        };
        let Some(id) = hit.id else {
            return hit.snippet.clone();
        };
        self.session.show(&id.to_string()).map_or_else(
            |_| "Duplicate or unavailable note ID".to_owned(),
            |note| note.body.clone(),
        )
    }
}

fn refresh(browser: &Browser, model: &mut Model) {
    model.hits = browser.session.search(&model.query);
    model.selected = model.selected.min(model.hits.len().saturating_sub(1));
}

const fn visible_start(selected: usize) -> usize {
    selected.saturating_sub(RESULT_ROWS - 1)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Notebook;
    use tempfile::TempDir;
    use urushi_tui_app::KeyEvent;

    #[test]
    fn typing_updates_the_query_without_terminal_io() {
        let temporary = TempDir::new().unwrap();
        let browser = Browser {
            session: ReadSession::open(&Notebook::new(temporary.path())).unwrap(),
            initial_query: String::new(),
        };
        let (mut model, _) = browser.init();
        browser.update(
            &mut model,
            Message::Input(Input::Key(KeyEvent::new(KeyCode::Char('x')))),
        );
        assert_eq!(model.query, "x");
    }

    #[test]
    fn selection_after_the_first_page_stays_visible() {
        assert_eq!(visible_start(0), 0);
        assert_eq!(visible_start(9), 0);
        assert_eq!(visible_start(10), 1);
        assert_eq!(visible_start(37), 28);
    }
}
