//! Intermediate example demonstrating async `Signal` constructors, combinators (`batch`,
//! `sequence`, `chain`, `merge`), and error recovery (`on_error`, `ignore_error`, `maybe_on_error`,
//! and `App::on_error`).

use core::time::Duration;

use iced::widget::{button, column, container, row, text};
use iced::{Alignment, Application, Element, Length, Program, Task, Theme};
use iced_tea::{App, Signal};

#[derive(Debug, Clone, PartialEq, Eq)]
enum Message {
    LoadInitial,
    InitialLoaded(String),
    RunParallelBatch,
    RunSequentialChain,
    TriggerHandledError,
    TriggerIgnoredError,
    TriggerFatalError,
    RecordStep(String),
    FallbackRecovered,
    ClearLog,
}

#[derive(Debug, Default)]
struct AsyncFetcherApp {
    status: String,
    logs: Vec<String>,
    errors_caught: usize,
    should_fail_next: bool,
}

impl AsyncFetcherApp {
    fn push_log(&mut self, entry: String) {
        self.logs.push(entry);
        if self.logs.len() > 8 {
            let overflow = self.logs.len() - 8;
            self.logs.drain(0..overflow);
        }
    }
}

impl App for AsyncFetcherApp {
    type Message = Message;

    fn boot() -> (Self, Option<Task<Self::Message>>) {
        let app = Self {
            status: "Booting...".to_owned(),
            logs: Vec::new(),
            errors_caught: 0,
            should_fail_next: false,
        };
        (app, Some(Task::done(Message::LoadInitial)))
    }

    fn config<P>(
        app: Application<P>,
    ) -> Application<impl Program<State = Self, Message = Self::Message, Theme = Theme>>
    where
        P: Program<State = Self, Message = Self::Message, Theme = Theme>,
    {
        app.title("iced-tea: Async Fetcher & Signal Combinators")
    }

    fn view(&self) -> Element<'_, Self::Message> {
        let log_lines = column(self.logs.iter().map(|entry| text(entry).into())).spacing(4);

        let content = column![
            text(format!("Status: {}", self.status)).size(24),
            text(format!("App::on_error count: {}", self.errors_caught)),
            row![
                button("Parallel Batch").on_press(Message::RunParallelBatch),
                button("Sequential Chain").on_press(Message::RunSequentialChain),
                button("Clear Log").on_press(Message::ClearLog),
            ]
            .spacing(8),
            row![
                button("Handled Error").on_press(Message::TriggerHandledError),
                button("Ignored Error").on_press(Message::TriggerIgnoredError),
                button("Fatal Error").on_press(Message::TriggerFatalError),
            ]
            .spacing(8),
            log_lines,
        ]
        .spacing(12)
        .align_x(Alignment::Start);

        container(content)
            .width(Length::Fill)
            .height(Length::Fill)
            .padding(24)
            .into()
    }

    fn update(&mut self, message: Self::Message) -> anyhow::Result<Signal<Self::Message, ()>> {
        match message {
            Message::LoadInitial => {
                "Fetching initial payload...".clone_into(&mut self.status);
                Ok(Signal::perform(
                    async {
                        tokio::time::sleep(Duration::from_millis(50)).await;
                        "Remote config v1".to_owned()
                    },
                    Message::InitialLoaded,
                ))
            }
            Message::InitialLoaded(payload) => {
                self.status = format!("Ready ({payload})");
                self.push_log(format!("Loaded: {payload}"));
                Signal::done()
            }
            Message::RunParallelBatch => {
                "Running parallel batch...".clone_into(&mut self.status);
                let from_future = Signal::future(async {
                    tokio::time::sleep(Duration::from_millis(25)).await;
                    Message::RecordStep("future() completed".to_owned())
                });
                let from_task =
                    Signal::from(Task::done(Message::RecordStep("Task::done via From".to_owned())));
                let merged = from_future.merge(from_task);
                Ok(Signal::batch([
                    merged,
                    Signal::delayed(Message::RecordStep("delayed() queued".to_owned())),
                ]))
            }
            Message::RunSequentialChain => {
                "Running sequential chain...".clone_into(&mut self.status);
                let first = Signal::msg(Message::RecordStep("step 1 (msg)".to_owned()));
                let second = Signal::delayed(Message::RecordStep("step 2 (delayed)".to_owned()));
                let chained = first.chain(second);
                Ok(Signal::sequence([
                    chained,
                    Signal::msg(Message::RecordStep("step 3 (sequence)".to_owned())),
                ]))
            }
            Message::TriggerHandledError => {
                self.should_fail_next = true;
                Ok(Signal::msg(Message::TriggerFatalError).on_error(Message::FallbackRecovered))
            }
            Message::TriggerIgnoredError => {
                self.should_fail_next = true;
                Ok(Signal::msg(Message::TriggerFatalError).ignore_error())
            }
            Message::TriggerFatalError => {
                if self.should_fail_next {
                    self.should_fail_next = false;
                }
                Err(anyhow::anyhow!("simulated upstream failure"))
            }
            Message::RecordStep(step) => {
                self.push_log(step);
                "Step recorded".clone_into(&mut self.status);
                Signal::done()
            }
            Message::FallbackRecovered => {
                "Recovered via Signal::on_error".clone_into(&mut self.status);
                self.push_log("Recovered from error boundary".to_owned());
                Signal::done()
            }
            Message::ClearLog => {
                self.logs.clear();
                "Logs cleared".clone_into(&mut self.status);
                Signal::msg(Message::RecordStep("log reset".to_owned()))
                    .maybe_on_error::<Message>(None)
                    .ok()
            }
        }
    }

    fn on_error(&mut self, error: &anyhow::Error) {
        self.errors_caught += 1;
        self.status = format!("App::on_error: {error:#}");
        self.push_log(format!("Unhandled error #{}: {error:#}", self.errors_caught));
    }
}

fn main() -> iced::Result {
    AsyncFetcherApp::run()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn boot_and_signal_combinators() {
        let (mut app, startup_task) = AsyncFetcherApp::boot();
        assert!(startup_task.is_some(), "async fetcher schedules an initial task");

        let batch = app.update(Message::RunParallelBatch).unwrap();
        assert!(
            matches!(batch, Signal::Batch(_)),
            "expected flattened Signal::Batch"
        );

        let seq = app.update(Message::RunSequentialChain).unwrap();
        assert!(
            matches!(seq, Signal::Sequence(_)),
            "expected flattened Signal::Sequence"
        );

        let handled = app.update(Message::TriggerHandledError).unwrap();
        assert!(
            matches!(handled, Signal::OnError(_, Some(Message::FallbackRecovered))),
            "expected error boundary with fallback"
        );

        let ignored = app.update(Message::TriggerIgnoredError).unwrap();
        assert!(
            matches!(ignored, Signal::OnError(_, None)),
            "expected error boundary ignoring error"
        );

        let err = app.update(Message::TriggerFatalError).unwrap_err();
        app.on_error(&err);
        assert_eq!(app.errors_caught, 1);
        assert!(app.status.contains("simulated upstream failure"));
        let _view = app.view();
    }
}
