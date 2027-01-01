use ratatui::{
    Frame,
    crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers},
    widgets::{Block, Borders, Paragraph},
};
use std::{env, fs, io};

struct App {
    text: String,
    filename: String,
    status: String,
    should_quit: bool,
}

impl App {
    fn new(filename: &str) -> Self {
        Self {
            text: String::new(),
            filename: filename.to_string(),
            status: String::from("Ctrl+S: save, Esc: exit"),
            should_quit: false,
        }
    }

    fn save(&mut self) {
        match fs::write(&self.filename, &self.text) {
            Ok(()) => self.status = format!("Saved to {}", self.filename),
            Err(e) => self.status = format!("Save failed: {e}"),
        }
    }

    fn render(&self, frame: &mut Frame) {
        let title = format!(" miniditor — {} | {} ", self.filename, self.status);
        let editor = Paragraph::new(self.text.as_str())
            .block(Block::default().borders(Borders::ALL).title(title));
        frame.render_widget(editor, frame.area());
    }
    fn handle_key(&mut self, key: KeyEvent) {
        if key.kind != KeyEventKind::Press {
            return;
        }

        if key.modifiers.contains(KeyModifiers::CONTROL) && key.code == KeyCode::Char('s') {
            self.save();
            return;
        }

        match key.code {
            KeyCode::Esc => self.should_quit = true,
            KeyCode::Char(c) => self.text.push(c),
            KeyCode::Backspace => {
                self.text.pop();
            }
            KeyCode::Enter => self.text.push('\n'),
            _ => {}
        }
    }
}

fn main() -> io::Result<()> {
    let filename = env::args()
        .nth(1)
        .unwrap_or_else(|| String::from("output.txt"));

    let mut app = App::new(&filename);
    ratatui::run(|terminal| {
        while !app.should_quit {
            terminal.draw(|frame| app.render(frame))?;

            let Event::Key(key) = event::read()? else {
                continue;
            };
            app.handle_key(key);
        }
        Ok(())
    })
}
