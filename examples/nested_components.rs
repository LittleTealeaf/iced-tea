//! Intermediate-advanced example demonstrating `Model`, `Component`, borrowed `Context<'a>`,
//! `OutMessage` routing via `map_update` / `empty_update`, `render_into` / `view_into`, and
//! custom `HandleMessage<T>` implementations.

use iced::widget::{button, column, container, row, text};
use iced::{Alignment, Application, Element, Length, Program, Task, Theme};
use iced_tea::{App, Component, HandleMessage, Model, Signal};

/// Ephemeral context borrowed by child components during updates and rendering.
#[derive(Debug, Clone, Copy)]
struct SharedContext<'a> {
    prefix: &'a str,
    step_size: i32,
}

/// Child component that emits outbound events (`OutMessage`) when a threshold is crossed.
#[derive(Debug, Default)]
struct StepCounter {
    value: i32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum StepCounterMsg {
    StepUp,
    StepDown,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum StepCounterOut {
    ThresholdReached(i32),
}

impl Model for StepCounter {
    type Message = StepCounterMsg;
    type OutMessage = StepCounterOut;
    type Context<'a> = SharedContext<'a>;

    fn update<'a>(
        &'a mut self,
        message: Self::Message,
        context: Self::Context<'a>,
    ) -> anyhow::Result<Signal<Self::Message, Self::OutMessage>> {
        match message {
            StepCounterMsg::StepUp => {
                self.value += context.step_size;
                if self.value >= 10 {
                    Signal::out(StepCounterOut::ThresholdReached(self.value)).ok()
                } else {
                    Signal::done()
                }
            }
            StepCounterMsg::StepDown => {
                self.value -= context.step_size;
                Signal::done()
            }
        }
    }
}

impl Component for StepCounter {
    fn render<'a>(&'a self, context: Self::Context<'a>) -> Element<'a, Self::Message> {
        row![
            text(format!("{}: {}", context.prefix, self.value)),
            button("-").on_press(StepCounterMsg::StepDown),
            button("+").on_press(StepCounterMsg::StepUp),
        ]
        .spacing(8)
        .align_y(Alignment::Center)
        .into()
    }
}

/// Void child component (`OutMessage = ()`) also implementing a custom `HandleMessage<i32>`.
#[derive(Debug, Default)]
struct StatusBadge {
    label: String,
    highlights: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum StatusBadgeMsg {
    SetLabel(String),
    Clear,
}

impl Model for StatusBadge {
    type Message = StatusBadgeMsg;
    type OutMessage = ();
    type Context<'a> = SharedContext<'a>;

    fn update<'a>(
        &'a mut self,
        message: Self::Message,
        _context: Self::Context<'a>,
    ) -> anyhow::Result<Signal<Self::Message, Self::OutMessage>> {
        match message {
            StatusBadgeMsg::SetLabel(label) => {
                self.label = label;
                self.highlights += 1;
            }
            StatusBadgeMsg::Clear => {
                "Normal".clone_into(&mut self.label);
            }
        }
        Signal::done()
    }
}

impl HandleMessage<i32> for StatusBadge {
    fn handle_message<'a>(
        &'a mut self,
        message: i32,
        context: Self::Context<'a>,
    ) -> anyhow::Result<Signal<Self::Message, Self::OutMessage>> {
        self.handle_message(
            StatusBadgeMsg::SetLabel(format!("Threshold {message} hit!")),
            context,
        )
    }
}

impl Component for StatusBadge {
    fn render<'a>(&'a self, context: Self::Context<'a>) -> Element<'a, Self::Message> {
        row![
            text(format!(
                "[{} | alerts: {}] {}",
                context.prefix, self.highlights, self.label
            )),
            button("Acknowledge").on_press(StatusBadgeMsg::Clear),
        ]
        .spacing(8)
        .align_y(Alignment::Center)
        .into()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum ParentMsg {
    Counter(StepCounterMsg),
    Badge(StatusBadgeMsg),
    RecordThreshold(i32),
    IncreaseStep,
}

impl From<StepCounterMsg> for ParentMsg {
    fn from(msg: StepCounterMsg) -> Self {
        Self::Counter(msg)
    }
}

impl From<StatusBadgeMsg> for ParentMsg {
    fn from(msg: StatusBadgeMsg) -> Self {
        Self::Badge(msg)
    }
}

#[derive(Debug)]
struct NestedComponentsApp {
    counter: StepCounter,
    badge: StatusBadge,
    step_size: i32,
}

impl NestedComponentsApp {
    const fn context(&self) -> SharedContext<'_> {
        SharedContext {
            prefix: "Meter",
            step_size: self.step_size,
        }
    }
}

impl Default for NestedComponentsApp {
    fn default() -> Self {
        Self {
            counter: StepCounter::default(),
            badge: StatusBadge {
                label: "Normal".to_owned(),
                highlights: 0,
            },
            step_size: 2,
        }
    }
}

impl App for NestedComponentsApp {
    type Message = ParentMsg;

    fn boot() -> (Self, Option<Task<Self::Message>>) {
        (Self::default(), None)
    }

    fn config<P>(
        app: Application<P>,
    ) -> Application<impl Program<State = Self, Message = Self::Message, Theme = Theme>>
    where
        P: Program<State = Self, Message = Self::Message, Theme = Theme>,
    {
        app.title("iced-tea: Nested Components")
    }

    fn view(&self) -> Element<'_, Self::Message> {
        let ctx = self.context();
        let content = column![
            self.counter.render_into(ctx),
            self.badge.view_into(ctx),
            row![
                text(format!("Step size: {}", self.step_size)),
                button("Step +1").on_press(ParentMsg::IncreaseStep),
            ]
            .spacing(8),
        ]
        .spacing(16);

        container(content)
            .width(Length::Fill)
            .height(Length::Fill)
            .padding(24)
            .into()
    }

    fn update(&mut self, message: Self::Message) -> anyhow::Result<Signal<Self::Message, ()>> {
        let ctx = SharedContext {
            prefix: "Meter",
            step_size: self.step_size,
        };
        match message {
            ParentMsg::Counter(msg) => self.counter.map_update(msg, ctx, |out| match out {
                StepCounterOut::ThresholdReached(val) => Signal::msg(ParentMsg::RecordThreshold(val)).ok(),
            }),
            ParentMsg::Badge(msg) => self.badge.empty_update(msg, ctx),
            ParentMsg::RecordThreshold(val) => {
                // Dispatch via custom `HandleMessage<i32>` and lift the resulting void signal.
                self.badge.handle_message(val, ctx)?.map_empty()
            }
            ParentMsg::IncreaseStep => {
                self.step_size += 1;
                Signal::done()
            }
        }
    }
}

fn main() -> iced::Result {
    NestedComponentsApp::run()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nested_component_routing_works() {
        let (mut app, _) = NestedComponentsApp::boot();
        for _ in 0..4 {
            let sig = app.update(ParentMsg::Counter(StepCounterMsg::StepUp)).unwrap();
            assert!(sig.is_done(), "below threshold should return Signal::Done");
        }
        assert_eq!(app.counter.value, 8);

        let threshold_sig = app.update(ParentMsg::Counter(StepCounterMsg::StepUp)).unwrap();
        assert!(
            matches!(threshold_sig, Signal::Message(ParentMsg::RecordThreshold(10))),
            "crossing threshold should emit RecordThreshold(10)"
        );

        let _ = app.update(ParentMsg::RecordThreshold(10)).unwrap();
        assert_eq!(app.badge.highlights, 1);
        assert_eq!(app.badge.label, "Threshold 10 hit!");

        let _ = app.update(ParentMsg::Badge(StatusBadgeMsg::Clear)).unwrap();
        assert_eq!(app.badge.label, "Normal");
        let _view = app.view();
    }
}
