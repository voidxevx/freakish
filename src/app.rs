//! Application

use std::{collections::HashMap, io::stdout};

use crossterm::{cursor::{self, MoveTo}, event::{self, Event, KeyCode}, execute, terminal::{self, Clear, ClearType, EnterAlternateScreen, LeaveAlternateScreen}};

use crate::widget::{Widget, WidgetCanvas, WidgetCoordinate, WidgetSize};

pub struct Application {
    canvas: WidgetCanvas,
    widgets: HashMap<u64, Box<dyn Widget>>,
    widget_id_idx: u64,
    unused_widget_ids: Vec<u64>,
}

impl Application {
    pub fn new() -> std::io::Result<Self> {
        Ok(Self {
            widgets: HashMap::new(),
            canvas: Application::calculate_canvas()?,
            widget_id_idx: 0,
            unused_widget_ids: Vec::new()
        })
    }

    pub fn centered(&self, width: u16, height: u16) -> (u16, u16) {
        let x = (self.canvas.bounds.width / 2) - (width / 2);
        let y = (self.canvas.bounds.height / 2) - (height / 2);
        (x, y)
    }

    fn calculate_canvas() -> std::io::Result<WidgetCanvas> {
        let (width, height) = terminal::size()?;
        Ok(WidgetCanvas {
            bounds: WidgetSize { width, height },
            origin: WidgetCoordinate { x: 0, y: 0 }
        })
    }

    fn open_terminal() -> std::io::Result<()> {
        execute!(stdout(), EnterAlternateScreen, Clear(ClearType::All), MoveTo(0, 0), cursor::Hide)?;
        terminal::enable_raw_mode()?;
        Ok(())
    }

    fn close_terminal() -> std::io::Result<()> {
        execute!(stdout(), LeaveAlternateScreen, cursor::Show)?;
        terminal::disable_raw_mode()?;
        Ok(())
    }

    pub fn add_widget(&mut self, widget: impl Widget + 'static) {
        let id = if let Some(id) = self.unused_widget_ids.pop() {
            id
        } else {
            let id = self.widget_id_idx;
            self.widget_id_idx += 1;
            id
        };

        self.widgets.insert(id, Box::new(widget));
    }

    fn render_widgets(&mut self) {
        let mut failed_widgets = Vec::new();

        for (id, widget) in &self.widgets {
            if let Err(_) = widget.render(&self.canvas) {
                failed_widgets.push(*id);
            }
        }

        for id in failed_widgets {
            self.widgets.remove(&id);
        }
    }

    pub fn run(&mut self) -> std::io::Result<()> {
        Application::open_terminal()?;

        loop {
            self.render_widgets();
            match event::read()? {
                Event::Key(event) => {


                    if event.code == KeyCode::Char('q') {
                        break;
                    }
                }

                _ => ()
            }
        }

        Application::close_terminal()
    }
}
