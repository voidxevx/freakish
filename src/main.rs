mod app;
mod widget;
use crate::{app::Application, widget::{TextWidget, split_text_into_lines}};

fn main() -> std::io::Result<()> {
    let mut app = Application::new()?;
    let (x, y) = app.centered(45, 7);
    app.add_widget(
        TextWidget::new(
            x, y - 10,
            45, None,
            "You're a freak!!! :) But that's what makes you special <3",
            widget::TextAlign::Center
        )
    );

    app.add_widget(
        TextWidget::new(
            30, 23,
            60, None,
            "heh, I can have multiple text boxes now (and this ones left aligned)",
            widget::TextAlign::Left
        )
    );
    app.run()
}
