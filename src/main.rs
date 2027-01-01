use std::io;
use ratatui::{
    crossterm::event::{self, Event, KeyCode, KeyEventKind},
    widgets::{Block, Borders},
};



fn main()->io::Result<()>{
    ratatui::run(|mut terminal| loop {
        terminal.draw(|frame| {
            let editor_box = Block::default()
                .borders(Borders::ALL)
                .title(" miniditor (press q to quit) ");
            frame.render_widget(editor_box, frame.area());
        })?;

        if let Event::Key(key) = event::read()? {
            if key.kind == KeyEventKind::Press
                && matches!(key.code, KeyCode::Char('q') | KeyCode::Esc)
            {
                break Ok(());
            }
        }
    })
}
