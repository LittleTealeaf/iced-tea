//! Full-featured task dashboard showcasing multi-component composition, borrowed contexts,
//! `HandleMessage`, async task combinators, error recovery, and `App::config` customization.

use core::time::Duration;

use iced::widget::{button, checkbox, column, container, row, text, text_input};
use iced::{Alignment, Application, Element, Length, Program, Task, Theme};
use iced_tea::{App, Component, HandleMessage, Model, Signal};

/// Borrowed read-only context passed down to dashboard components.
#[derive(Debug, Clone, Copy)]
struct DashboardContext<'a> {
    total_tasks: usize,
    completed_tasks: usize,
    dark_mode: bool,
    filter: TaskFilter,
    workspace_name: &'a str,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
enum TaskFilter {
    #[default]
    All,
    Active,
    Completed,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct TaskEntry {
    id: u64,
    title: String,
    completed: bool,
}

// --- Task Editor Component ---

#[derive(Debug, Default)]
struct TaskEditor {
    draft: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum EditorMsg {
    DraftChanged(String),
    Submit,
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum EditorOut {
    CreateTask(String),
    ValidationError(String),
}

impl Model for TaskEditor {
    type Message = EditorMsg;
    type OutMessage = EditorOut;
    type Context<'a> = DashboardContext<'a>;

    fn update<'a>(
        &'a mut self,
        message: Self::Message,
        _context: Self::Context<'a>,
    ) -> anyhow::Result<Signal<Self::Message, Self::OutMessage>> {
        match message {
            EditorMsg::DraftChanged(value) => {
                self.draft = value;
                Signal::done()
            }
            EditorMsg::Submit => {
                let trimmed = self.draft.trim().to_owned();
                if trimmed.is_empty() {
                    Signal::out(EditorOut::ValidationError(
                        "Task title cannot be empty".to_owned(),
                    ))
                    .ok()
                } else {
                    self.draft.clear();
                    Signal::out(EditorOut::CreateTask(trimmed)).ok()
                }
            }
        }
    }
}

impl Component for TaskEditor {
    fn render<'a>(&'a self, context: Self::Context<'a>) -> Element<'a, Self::Message> {
        let placeholder = format!("Add a task to {}...", context.workspace_name);
        row![
            text_input(&placeholder, &self.draft)
                .on_input(EditorMsg::DraftChanged)
                .on_submit(EditorMsg::Submit)
                .width(Length::Fill),
            button("Add").on_press(EditorMsg::Submit),
        ]
        .spacing(8)
        .align_y(Alignment::Center)
        .into()
    }
}

// --- Task List Component ---

#[derive(Debug, Default)]
struct TaskList {
    next_id: u64,
    items: Vec<TaskEntry>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum ListMsg {
    Toggle(u64),
    Delete(u64),
    SyncRemote,
    SyncedCount(usize),
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum ListOut {
    TaskChanged(String),
}

impl Model for TaskList {
    type Message = ListMsg;
    type OutMessage = ListOut;
    type Context<'a> = DashboardContext<'a>;

    fn update<'a>(
        &'a mut self,
        message: Self::Message,
        _context: Self::Context<'a>,
    ) -> anyhow::Result<Signal<Self::Message, Self::OutMessage>> {
        match message {
            ListMsg::Toggle(id) => {
                if let Some(item) = self.items.iter_mut().find(|entry| entry.id == id) {
                    item.completed = !item.completed;
                    return Signal::out(ListOut::TaskChanged(format!("Toggled '{}'", item.title))).ok();
                }
                Signal::done()
            }
            ListMsg::Delete(id) => {
                self.items.retain(|entry| entry.id != id);
                Signal::out(ListOut::TaskChanged(format!("Deleted task #{id}"))).ok()
            }
            ListMsg::SyncRemote => {
                let count = self.items.len();
                Ok(Signal::perform(
                    async move {
                        tokio::time::sleep(Duration::from_millis(20)).await;
                        count
                    },
                    ListMsg::SyncedCount,
                ))
            }
            ListMsg::SyncedCount(count) => {
                Signal::out(ListOut::TaskChanged(format!("Synced {count} tasks"))).ok()
            }
        }
    }
}

/// Custom `HandleMessage<String>` allows parent components to append new tasks directly.
impl HandleMessage<String> for TaskList {
    fn handle_message<'a>(
        &'a mut self,
        message: String,
        _context: Self::Context<'a>,
    ) -> anyhow::Result<Signal<Self::Message, Self::OutMessage>> {
        self.next_id += 1;
        let id = self.next_id;
        self.items.push(TaskEntry {
            id,
            title: message.clone(),
            completed: false,
        });
        Signal::out(ListOut::TaskChanged(format!("Added '{message}' (#{id})"))).ok()
    }
}

impl Component for TaskList {
    fn render<'a>(&'a self, context: Self::Context<'a>) -> Element<'a, Self::Message> {
        let visible = self.items.iter().filter(|item| match context.filter {
            TaskFilter::All => true,
            TaskFilter::Active => !item.completed,
            TaskFilter::Completed => item.completed,
        });

        let rows = column(visible.map(|item| {
            let id = item.id;
            row![
                checkbox(item.completed)
                    .label(&item.title)
                    .on_toggle(move |_| ListMsg::Toggle(id)),
                button("Remove").on_press(ListMsg::Delete(id)),
            ]
            .spacing(12)
            .align_y(Alignment::Center)
            .into()
        }))
        .spacing(8);

        rows.into()
    }
}

// --- Notification Banner Component (OutMessage = ()) ---

#[derive(Debug, Default)]
struct NotificationBanner {
    notice: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum BannerMsg {
    Show(String),
    Dismiss,
}

impl Model for NotificationBanner {
    type Message = BannerMsg;
    type OutMessage = ();
    type Context<'a> = DashboardContext<'a>;

    fn update<'a>(
        &'a mut self,
        message: Self::Message,
        _context: Self::Context<'a>,
    ) -> anyhow::Result<Signal<Self::Message, Self::OutMessage>> {
        match message {
            BannerMsg::Show(notice) => {
                self.notice = Some(notice);
            }
            BannerMsg::Dismiss => {
                self.notice = None;
            }
        }
        Signal::done()
    }
}

impl Component for NotificationBanner {
    fn render<'a>(&'a self, context: Self::Context<'a>) -> Element<'a, Self::Message> {
        let summary = format!(
            "{} — {}/{} complete ({})",
            context.workspace_name,
            context.completed_tasks,
            context.total_tasks,
            if context.dark_mode { "Dark" } else { "Light" }
        );

        let message = self.notice.as_deref().unwrap_or("No active notifications");
        row![
            text(summary),
            text(format!("| {message}")),
            button("Dismiss").on_press(BannerMsg::Dismiss),
        ]
        .spacing(10)
        .align_y(Alignment::Center)
        .into()
    }
}

// --- Root Dashboard Application ---

#[derive(Debug, Clone, PartialEq, Eq)]
enum DashboardMsg {
    Editor(EditorMsg),
    List(ListMsg),
    Banner(BannerMsg),
    CreateTask(String),
    SetFilter(TaskFilter),
    ToggleTheme,
    RunWorkflowCheck,
    SimulateRecoverableError,
    SimulatedError,
}

impl From<EditorMsg> for DashboardMsg {
    fn from(msg: EditorMsg) -> Self {
        Self::Editor(msg)
    }
}

impl From<ListMsg> for DashboardMsg {
    fn from(msg: ListMsg) -> Self {
        Self::List(msg)
    }
}

impl From<BannerMsg> for DashboardMsg {
    fn from(msg: BannerMsg) -> Self {
        Self::Banner(msg)
    }
}

#[derive(Debug)]
struct TaskDashboardApp {
    editor: TaskEditor,
    list: TaskList,
    banner: NotificationBanner,
    filter: TaskFilter,
    dark_mode: bool,
}

impl Default for TaskDashboardApp {
    fn default() -> Self {
        Self {
            editor: TaskEditor::default(),
            list: TaskList {
                next_id: 2,
                items: vec![
                    TaskEntry {
                        id: 1,
                        title: "Design Signal combinators".to_owned(),
                        completed: true,
                    },
                    TaskEntry {
                        id: 2,
                        title: "Add binary-size tracking".to_owned(),
                        completed: false,
                    },
                ],
            },
            banner: NotificationBanner {
                notice: Some("Workspace ready".to_owned()),
            },
            filter: TaskFilter::All,
            dark_mode: true,
        }
    }
}

impl TaskDashboardApp {
    fn context(&self) -> DashboardContext<'_> {
        let completed_tasks = self.list.items.iter().filter(|item| item.completed).count();
        DashboardContext {
            total_tasks: self.list.items.len(),
            completed_tasks,
            dark_mode: self.dark_mode,
            filter: self.filter,
            workspace_name: "iced-tea",
        }
    }

    const fn theme(&self) -> Theme {
        if self.dark_mode { Theme::Dark } else { Theme::Light }
    }
}

impl App for TaskDashboardApp {
    type Message = DashboardMsg;

    fn boot() -> (Self, Option<Task<Self::Message>>) {
        (Self::default(), Some(Task::done(DashboardMsg::RunWorkflowCheck)))
    }

    fn config<P>(
        app: Application<P>,
    ) -> Application<impl Program<State = Self, Message = Self::Message, Theme = Theme>>
    where
        P: Program<State = Self, Message = Self::Message, Theme = Theme>,
    {
        app.title("iced-tea: Task Dashboard").theme(Self::theme)
    }

    fn view(&self) -> Element<'_, Self::Message> {
        let ctx = self.context();
        let controls = row![
            button("All").on_press(DashboardMsg::SetFilter(TaskFilter::All)),
            button("Active").on_press(DashboardMsg::SetFilter(TaskFilter::Active)),
            button("Completed").on_press(DashboardMsg::SetFilter(TaskFilter::Completed)),
            button("Sync").on_press(DashboardMsg::List(ListMsg::SyncRemote)),
            button("Theme").on_press(DashboardMsg::ToggleTheme),
            button("Test Recovery").on_press(DashboardMsg::SimulateRecoverableError),
        ]
        .spacing(8);

        let content = column![
            self.banner.view_into(ctx),
            self.editor.render_into(ctx),
            controls,
            self.list.render_into(ctx),
        ]
        .spacing(16);

        container(content)
            .width(Length::Fill)
            .height(Length::Fill)
            .padding(24)
            .into()
    }

    fn update(&mut self, message: Self::Message) -> anyhow::Result<Signal<Self::Message, ()>> {
        let ctx = DashboardContext {
            total_tasks: self.list.items.len(),
            completed_tasks: self.list.items.iter().filter(|item| item.completed).count(),
            dark_mode: self.dark_mode,
            filter: self.filter,
            workspace_name: "iced-tea",
        };

        match message {
            DashboardMsg::Editor(msg) => self.editor.map_update(msg, ctx, |out| match out {
                EditorOut::CreateTask(title) => Signal::msg(DashboardMsg::CreateTask(title)).ok(),
                EditorOut::ValidationError(err) => {
                    Signal::msg(DashboardMsg::Banner(BannerMsg::Show(err))).ok()
                }
            }),
            DashboardMsg::CreateTask(title) => self.list.handle_message(title, ctx)?.map(|out| match out {
                ListOut::TaskChanged(summary) => {
                    Signal::msg(DashboardMsg::Banner(BannerMsg::Show(summary))).ok()
                }
            }),
            DashboardMsg::List(msg) => self.list.map_update(msg, ctx, |out| match out {
                ListOut::TaskChanged(summary) => {
                    Signal::msg(DashboardMsg::Banner(BannerMsg::Show(summary))).ok()
                }
            }),
            DashboardMsg::Banner(msg) => self.banner.empty_update(msg, ctx),
            DashboardMsg::SetFilter(filter) => {
                self.filter = filter;
                Signal::done()
            }
            DashboardMsg::ToggleTheme => {
                self.dark_mode = !self.dark_mode;
                Signal::done()
            }
            DashboardMsg::RunWorkflowCheck => {
                let startup_notice = Signal::delayed(DashboardMsg::Banner(BannerMsg::Show(
                    "Startup check complete".to_owned(),
                )));
                let sync = Signal::msg(DashboardMsg::List(ListMsg::SyncRemote));
                Ok(startup_notice.chain(sync))
            }
            DashboardMsg::SimulateRecoverableError => Ok(Signal::batch([
                Signal::msg(DashboardMsg::SimulatedError).on_error(DashboardMsg::Banner(BannerMsg::Show(
                    "Recovered from simulated sync error".to_owned(),
                ))),
                Signal::msg(DashboardMsg::SimulatedError).ignore_error(),
            ])),
            DashboardMsg::SimulatedError => Err(anyhow::anyhow!("simulated dashboard failure")),
        }
    }

    fn on_error(&mut self, error: &anyhow::Error) {
        self.banner.notice = Some(format!("Unhandled dashboard error: {error:#}"));
    }
}

fn main() -> iced::Result {
    TaskDashboardApp::run()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dashboard_end_to_end_state_flow() {
        let (mut app, startup_task) = TaskDashboardApp::boot();
        assert!(
            startup_task.is_some(),
            "dashboard schedules startup workflow check"
        );
        assert_eq!(app.list.items.len(), 2);

        // Validation error on empty draft
        let err_sig = app.update(DashboardMsg::Editor(EditorMsg::Submit)).unwrap();
        assert!(matches!(
            err_sig,
            Signal::Message(DashboardMsg::Banner(BannerMsg::Show(_)))
        ));

        // Add task via Editor -> TaskList::handle_message
        let _ = app
            .update(DashboardMsg::Editor(EditorMsg::DraftChanged(
                "Verify release pipeline".to_owned(),
            )))
            .unwrap();
        let add_sig = app.update(DashboardMsg::Editor(EditorMsg::Submit)).unwrap();
        assert!(matches!(
            add_sig,
            Signal::Message(DashboardMsg::CreateTask(ref t)) if t == "Verify release pipeline"
        ));
        let create_sig = app
            .update(DashboardMsg::CreateTask("Verify release pipeline".to_owned()))
            .unwrap();
        assert_eq!(app.list.items.len(), 3);
        assert!(matches!(
            create_sig,
            Signal::Message(DashboardMsg::Banner(BannerMsg::Show(_)))
        ));

        // Toggle filter & theme
        let _ = app.update(DashboardMsg::SetFilter(TaskFilter::Active)).unwrap();
        let _ = app.update(DashboardMsg::ToggleTheme).unwrap();
        assert!(!app.dark_mode);
        assert_eq!(app.theme(), Theme::Light);

        // Combinators & error handling
        let check_sig = app.update(DashboardMsg::RunWorkflowCheck).unwrap();
        assert!(matches!(check_sig, Signal::Sequence(_)));

        let rec_sig = app.update(DashboardMsg::SimulateRecoverableError).unwrap();
        assert!(matches!(rec_sig, Signal::Batch(_)));

        let fatal = app.update(DashboardMsg::SimulatedError).unwrap_err();
        app.on_error(&fatal);
        assert!(
            app.banner
                .notice
                .as_deref()
                .is_some_and(|n| n.contains("simulated dashboard failure")),
            "on_error should populate notification banner"
        );

        let _view = app.view();
    }
}
