//! Widget

use std::{io::stdout, vec};

use crossterm::{cursor::{MoveRight, MoveTo, MoveToColumn, MoveToRow}, execute, style::Print};

pub trait Widget {
    fn render(&self, canvas: &WidgetCanvas) -> std::io::Result<()>;
}

pub struct WidgetCanvas {
    pub origin: WidgetCoordinate,
    pub bounds: WidgetSize,
}

pub struct WidgetCoordinate {
    pub x: u16,
    pub y: u16,
}

pub struct WidgetSize {
    pub width: u16,
    pub height: u16,
}

pub struct TextWidget {
    position: WidgetCoordinate,
    size: WidgetSize,
    text: Vec<String>,
    align: TextAlign,
}

pub enum TextAlign {
    Center,
    Left,
    Right,
}

impl TextWidget {
    pub fn new<S>(
        x: u16, y: u16,
        width: u16,
        height: Option<u16>,
        msg: S,
        align: TextAlign
    ) -> Self
    where
        S: Into<String>
    {
        let lines = split_text_into_lines(msg.into(), width - 4);

        Self {
            position: WidgetCoordinate { x, y },
            size: WidgetSize { width, height: height.unwrap_or((lines.len() + 2) as u16) },
            text: lines,
            align
        }
    }
}

impl Widget for TextWidget {
    fn render(&self, canvas: &WidgetCanvas) -> std::io::Result<()> {
        let start_x = canvas.origin.x + self.position.x;
        let start_y = canvas.origin.y + self.position.y;

        execute!(stdout(),
            MoveTo(start_x, start_y),
            Print("╔"),
            Print("═".repeat((self.size.width - 2) as usize)),
            Print("╗")
        )?;
        for (idx, line) in self.text.iter().enumerate() {
            if idx + 2 > self.size.height as usize {
                break;
            }

            match &self.align {
                TextAlign::Left => {
                    let formatted = format!("║ {}", line);
                    execute!(stdout(),
                        MoveTo(start_x, start_y + (idx + 1) as u16),
                        Print(formatted),
                        MoveTo(start_x + self.size.width - 2, start_y + (idx + 1) as u16),
                        Print(" ║")
                    )?;
                },

                TextAlign::Right => todo!(),

                TextAlign::Center => {
                    let line_offset =
                        u16::checked_sub((self.size.width / 2), (line.len() / 2) as u16)
                        .unwrap_or(0);

                    execute!(stdout(),
                        MoveTo(start_x, start_y + (idx + 1) as u16),
                        Print("║"),
                        MoveToColumn(start_x + line_offset as u16),
                        Print(line),
                        MoveTo(start_x + self.size.width - 1, start_y + (idx + 1) as u16),
                        Print("║"),
                    )?;
                }
            }
        }

        for idx in self.text.len()..self.size.height as usize - self.text.len() {
            execute!(stdout(),
                MoveTo(start_x, start_y + (idx + 1) as u16),
                Print("║"),
                MoveTo(start_x + self.size.width - 1, start_y + (idx + 1) as u16),
                Print("║")
            )?;
        }

        execute!(stdout(),
            MoveTo(start_x, start_y + self.size.height - 1),
            Print("╚"),
            Print("═".repeat((self.size.width - 2) as usize)),
            Print("╝")
        )?;

        Ok(())
    }
}


pub fn split_text_into_lines(
    msg: String,
    width: u16
) -> Vec<String> {
    // Base case:
    // If the text already fits the bounds,
    // return it
    if msg.len() < width as usize{
        return vec![msg]
    }

    // starts at the cutoff point and works its way down until it
    // reaches a space.
    let mut start = width as usize - 1;
    while msg.chars().nth(start).unwrap() != ' ' && start > 0 {
        start -= 1;
    }

    // If there is no space
    // then it will just return the whole
    // word.
    // This will have issue when printed.
    if start == 0 {
        return vec![msg]
    }

    // Breaks the string into two parts at
    // the rounded cutoff point
    let this = &msg[..start];
    let next = &msg[start+1..];

    // Attempt to break the next half of the
    // message and append it to this list.
    let mut lines = vec![this.into()];
    lines.append(&mut split_text_into_lines(next.into(), width));
    lines
}
