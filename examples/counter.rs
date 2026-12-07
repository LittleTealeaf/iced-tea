//! Minimal `iced-tea` counter example demonstrating the `App` trait and basic `Signal` returns.

use iced::widget::{button, column, container, row, text};
use iced::{Alignment, Application, Element, Length, Program, Task, Theme};
use iced_tea::{App, Signal};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Message {
    Increment,
    Decrement,
    Reset,
}

#[derive(Debug, Default)]
struct CounterApp {
    count: i32,
}

impl App for CounterApp {
    type Message = Message;

    fn boot() -> (Self, Option<Task<Self::Message>>) {
        (Self::default(), None)
    }

    fn config<P>(
        app: Application<P>,
    ) -> Application<impl Program<State = Self, Message = Self::Message, Theme = Theme>>
    where
        P: Program<State = Self, Message = Self::Message, Theme = Theme>,
    {
        app.title("iced-tea: Minimal Counter")
    }

    fn view(&self) -> Element<'_, Self::Message> {
        let content = column![
            text(format!("Count: {}", self.count)).size(32),
            row![
                button("-").on_press(Message::Decrement),
                button("Reset").on_press(Message::Reset),
                button("+").on_press(Message::Increment),
            ]
            .spacing(10),
        ]
        .spacing(16)
        .align_x(Alignment::Center);

        container(content)
            .width(Length::Fill)
            .height(Length::Fill)
            .center_x(Length::Fill)
            .center_y(Length::Fill)
            .into()
    }

    fn update(&mut self, message: Self::Message) -> anyhow::Result<Signal<Self::Message, ()>> {
        match message {
            Message::Increment => {
                self.count += 1;
                Signal::Done.ok()
            }
            Message::Decrement => {
                self.count -= 1;
                Signal::done()
            }
            Message::Reset => {
                self.count = 0;
                Signal::done()
            }
        }
    }
}

fn main() -> iced::Result {
    CounterApp::run()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counter_updates_correctly() {
        let (mut app, startup_task) = CounterApp::boot();
        assert!(startup_task.is_none(), "minimal counter has no startup task");
        assert_eq!(app.count, 0);

        let sig = app.update(Message::Increment).unwrap();
        assert!(sig.is_done(), "increment should finish immediately");
        assert_eq!(app.count, 1);

        let sig = app.update(Message::Decrement).unwrap();
        assert!(sig.is_done(), "decrement should finish immediately");
        assert_eq!(app.count, 0);

        let _ = app.update(Message::Increment).unwrap();
        let _ = app.update(Message::Reset).unwrap();
        assert_eq!(app.count, 0);
        let _view = app.view();
    }
}
