#![cfg_attr(windows, windows_subsystem = "windows")]

mod store;
mod text_field;
mod tray;

use futures::StreamExt;
use gpui::{
    ActivationPolicy, AnyElement, App, AsyncApp, Bounds, ClickEvent, Context, Entity, FocusHandle, KeyDownEvent,
    PathPromptOptions, Pixels, PromptButton, PromptLevel, QuitMode, Role, SharedString, TitlebarOptions, Toggled, Window, WindowBounds,
    WindowHandle, WindowOptions, div, point, prelude::*, px, rgb, size,
};
use std::{
    fs::File,
    path::{Path, PathBuf},
    sync::Arc,
};
use store::{Choice, Outcome, Project, Store};
use text_field::TextField;
use tray::Action;
use tray_icon::menu::MenuEvent;

struct Model {
    /// The error is shown instead of the projects, so a damaged setup is never overwritten.
    store: store::Result<Store>,
    window: Option<WindowHandle<Main>>,
    /// A question is open. Other switches are ignored until it is answered.
    asking: bool,
    /// Keeps a second copy of the app away from the saved setup.
    _lock: Option<File>,
}

struct Main {
    model: Entity<Model>,
    focus: FocusHandle,
    form: Option<Form>,
}

/// Adds a project, or edits the one in `editing`.
struct Form {
    editing: Option<u64>,
    folder: PathBuf,
    name: Entity<TextField>,
    search: Entity<TextField>,
    files: Vec<PathBuf>,
    base: Option<PathBuf>,
    variants: Vec<PathBuf>,
    error: Option<String>,
}

fn main() {
    let app = gpui_platform::application();
    let model: std::rc::Rc<std::cell::OnceCell<Entity<Model>>> = Default::default();
    app.on_reopen({
        let model = model.clone();
        move |cx| {
            if let Some(model) = model.get().cloned() {
                cx.spawn(async move |cx| _ = show_window(&model, cx).await).detach();
            }
        }
    });
    app.run(move |cx| _ = model.set(start(cx)));
}

fn start(cx: &mut App) -> Entity<Model> {
    cx.set_activation_policy(ActivationPolicy::Accessory);
    let opened = dirs::data_local_dir()
        .ok_or_else(|| "Could not find your app data folder.".to_string())
        .map(|dir| dir.join("EnvChanger"))
        .and_then(|dir| Ok((store::lock(&dir)?, Store::open(dir)?)));
    let (store, lock) = match opened {
        Ok((lock, store)) => (Ok(store), Some(lock)),
        Err(error) => (Err(error), None),
    };
    let needs_window = store.as_ref().map_or(true, |s| s.projects().is_empty());
    let usable = store.is_ok();
    let model = cx.new(|_| Model { store, window: None, asking: false, _lock: lock });

    if usable {
        cx.set_quit_mode(QuitMode::Explicit);
        let tray = tray::create();
        tray::refresh(&tray, model.read(cx).store.as_ref().ok());
        cx.observe(&model, move |model, cx| tray::refresh(&tray, model.read(cx).store.as_ref().ok())).detach();
    } else {
        // Only the error window is shown.
        cx.set_quit_mode(QuitMode::LastWindowClosed);
    }

    let (sender, mut events) = futures::channel::mpsc::unbounded();
    MenuEvent::set_event_handler(Some(Arc::new(move |event: MenuEvent| _ = sender.unbounded_send(event))));
    let menu_model = model.clone();
    cx.spawn(async move |cx| {
        while let Some(event) = events.next().await {
            let model = menu_model.clone();
            match tray::parse(&event.id.0) {
                Some(Action::Quit) => cx.update(|cx| cx.quit()),
                Some(Action::Manage) => _ = show_window(&model, cx).await,
                // Not awaited, so choices made while a question is open are ignored, not queued.
                Some(Action::Switch(id, target)) => {
                    cx.spawn(async move |cx| switch(&model, id, target.as_deref(), cx).await).detach()
                }
                None => {}
            }
        }
    })
    .detach();

    if needs_window {
        let model = model.clone();
        cx.spawn(async move |cx| _ = show_window(&model, cx).await).detach();
    }
    model
}

async fn switch(model: &Entity<Model>, id: u64, target: Option<&Path>, cx: &mut AsyncApp) {
    let mut answer: Option<(Choice, store::Edits)> = None;
    loop {
        let result: store::Result<(Outcome, String)> = model.update(cx, |model, cx| {
            // Always redraw the menu, because the system has already moved the checkmark.
            cx.notify();
            if model.asking {
                return Ok((Outcome::Done, String::new()));
            }
            let store = model.store.as_mut().map_err(|e| e.clone())?;
            let outcome = store.switch(id, target, answer.as_ref().map(|(c, e)| (*c, e)))?;
            Ok((outcome, store::active_label(store.project(id)?)))
        });
        match result {
            Ok((Outcome::Done, _)) => return,
            Ok((Outcome::Ask(edits), active)) => {
                let detail = if edits.variant_changed {
                    format!(
                        "{active} has also changed since the last switch. Saving will overwrite those changes with your edits."
                    )
                } else {
                    format!("Save your edits to {active}, or discard them?")
                };
                let save = format!("Save to {active}");
                let buttons = [PromptButton::ok(save), PromptButton::new("Discard Edits"), PromptButton::cancel("Cancel")];
                let choice = match ask(model, "The base file has unsaved edits", &detail, &buttons, cx).await {
                    Some(0) => Choice::Save,
                    Some(1) => Choice::Discard,
                    _ => return,
                };
                answer = Some((choice, edits));
            }
            Err(error) => {
                ask(model, "Could not switch", &error, &[PromptButton::ok("OK")], cx).await;
                return;
            }
        }
    }
}

/// Shows a question in the main window. Returns the position of the chosen button.
async fn ask(
    model: &Entity<Model>,
    message: &str,
    detail: &str,
    buttons: &[PromptButton],
    cx: &mut AsyncApp,
) -> Option<usize> {
    if model.update(cx, |model, _| std::mem::replace(&mut model.asking, true)) {
        return None;
    }
    let mut choice = None;
    if let Some(window) = show_window(model, cx).await {
        let answer =
            window.update(cx, |_, window, cx| window.prompt(PromptLevel::Warning, message, Some(detail), buttons, cx));
        if let Ok(answer) = answer {
            choice = answer.await.ok();
        }
    }
    model.update(cx, |model, _| model.asking = false);
    choice
}

async fn show_window(model: &Entity<Model>, cx: &mut AsyncApp) -> Option<WindowHandle<Main>> {
    cx.update(|cx| cx.activate(true));
    if let Some(window) = model.read_with(cx, |model, _| model.window)
        && window.update(cx, |_, window, _| window.activate_window()).is_ok()
    {
        return Some(window);
    }
    let task = cx.update(|cx| {
        let model = model.clone();
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(window_bounds(cx))),
            window_min_size: Some(size(px(400.), px(320.))),
            titlebar: Some(TitlebarOptions { title: Some("EnvChanger".into()), ..Default::default() }),
            ..Default::default()
        };
        cx.open_window(options, move |window, cx| {
            cx.new(|cx| {
                cx.observe(&model, |_, _, cx| cx.notify()).detach();
                let focus = cx.focus_handle();
                window.focus(&focus, cx);
                Main { model, focus, form: None }
            })
        })
    });
    match task.await {
        Ok(window) => {
            model.update(cx, |model, _| model.window = Some(window));
            Some(window)
        }
        Err(error) => {
            eprintln!("Could not open the window: {error}");
            None
        }
    }
}

/// Next to the notification area on Windows, else in the middle of the screen.
fn window_bounds(cx: &App) -> Bounds<Pixels> {
    if cfg!(windows)
        && let Some(display) = cx.primary_display()
    {
        let (area, size) = (display.visible_bounds(), size(px(440.), px(480.)));
        // The size leaves out the title bar, so the bottom gap has to cover it.
        return Bounds::new(point(area.right() - size.width - px(12.), area.bottom() - size.height - px(44.)), size);
    }
    Bounds::centered(None, size(px(560.), px(560.)), cx)
}

impl Form {
    fn new(folder: PathBuf, project: Option<&Project>, cx: &mut Context<Main>) -> Self {
        let search = cx.new(|cx| TextField::new("Search files", String::new(), cx));
        cx.observe(&search, |_, _, cx| cx.notify()).detach();
        let name = project.map_or_else(|| store::file_name(&folder), |p| p.name.clone());
        let (mut files, error) = match store::list_files(&folder) {
            Ok(files) => (files, None),
            Err(error) => (Vec::new(), Some(error)),
        };
        if let Some(project) = project {
            for file in std::iter::once(&project.base).chain(&project.variants) {
                if !files.contains(file) {
                    files.push(file.clone());
                }
            }
        }
        Self {
            editing: project.map(|p| p.id),
            name: cx.new(|cx| TextField::new("Project name", name, cx)),
            base: project.map(|p| p.base.clone()),
            variants: project.map_or_else(Vec::new, |p| p.variants.clone()),
            search,
            folder,
            files,
            error,
        }
    }

    /// Marked files always match, so a search never hides what will be saved.
    fn matches(&self, file: &Path, search: &str) -> bool {
        self.base.as_deref() == Some(file)
            || self.variants.iter().any(|v| v == file)
            || contains_ignoring_case(&self.shown_name(file), search.trim())
    }

    fn shown_name(&self, file: &Path) -> String {
        file.strip_prefix(&self.folder).unwrap_or(file).display().to_string()
    }

    fn toggle_base(&mut self, file: &Path) {
        self.error = None;
        self.variants.retain(|v| v != file);
        self.base = if self.base.as_deref() == Some(file) { None } else { Some(file.into()) };
    }

    fn toggle_variant(&mut self, file: &Path) {
        self.error = None;
        if self.variants.iter().any(|v| v == file) {
            self.variants.retain(|v| v != file);
            return;
        }
        if self.base.as_deref() == Some(file) {
            self.base = None;
        }
        self.variants.push(file.into());
    }
}

impl Main {
    fn choose_folder(&mut self, cx: &mut Context<Self>) {
        let picked = cx.prompt_for_paths(PathPromptOptions {
            files: false,
            directories: true,
            multiple: false,
            prompt: Some("Choose Project".into()),
        });
        cx.spawn(async move |this, cx| {
            if let Ok(Ok(Some(mut paths))) = picked.await
                && let Some(folder) = paths.pop()
            {
                _ = this.update(cx, |this, cx| {
                    this.form = Some(Form::new(folder, None, cx));
                    cx.notify();
                });
            }
        })
        .detach();
    }

    fn choose_files(&mut self, cx: &mut Context<Self>) {
        let picked = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: true,
            prompt: Some("Add to List".into()),
        });
        cx.spawn(async move |this, cx| {
            if let Ok(Ok(Some(paths))) = picked.await {
                _ = this.update(cx, |this, cx| {
                    if let Some(form) = &mut this.form {
                        for path in paths {
                            if !form.files.contains(&path) {
                                form.files.push(path);
                            }
                        }
                        cx.notify();
                    }
                });
            }
        })
        .detach();
    }

    fn save(&mut self, cx: &mut Context<Self>) {
        let Some(form) = &mut self.form else { return };
        let name = form.name.read(cx).text.clone();
        let result = self.model.update(cx, |model, cx| {
            cx.notify();
            let store = model.store.as_mut().map_err(|e| e.clone())?;
            match (form.editing, &form.base) {
                (Some(id), _) => store.edit(id, &name, &form.variants),
                (None, Some(base)) => store.add(&name, &form.folder, base, &form.variants),
                (None, None) => Err("Choose a base file.".into()),
            }
        });
        match result {
            Ok(()) => self.form = None,
            Err(error) => form.error = Some(error),
        }
        cx.notify();
    }

    fn edit(&mut self, id: u64, cx: &mut Context<Self>) {
        let project = self.model.read(cx).store.as_ref().ok().and_then(|s| s.project(id).ok()).cloned();
        if let Some(project) = project {
            self.form = Some(Form::new(project.folder.clone(), Some(&project), cx));
            cx.notify();
        }
    }

    fn remove(&mut self, project: &Project, cx: &mut Context<Self>) {
        let (model, project) = (self.model.clone(), project.clone());
        cx.spawn(async move |_, cx| {
            if project.active.is_some() {
                let message = format!("Remove “{}”?", project.name);
                let detail = format!(
                    "{} is active, and the saved original will be deleted. To keep it, cancel and switch to Original first.",
                    store::active_label(&project)
                );
                let buttons = [PromptButton::cancel("Cancel"), PromptButton::new("Remove Anyway")];
                if ask(&model, &message, &detail, &buttons, cx).await != Some(1) {
                    return;
                }
            }
            let result = model.update(cx, |model, cx| {
                cx.notify();
                model.store.as_mut().map_err(|e| e.clone())?.remove(project.id)
            });
            if let Err(error) = result {
                ask(&model, "Could not remove the project completely", &error, &[PromptButton::ok("OK")], cx).await;
            }
        })
        .detach();
    }

    fn key_down(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let key = &event.keystroke;
        match key.key.as_str() {
            "tab" if key.modifiers.shift => window.focus_prev(cx),
            "tab" => window.focus_next(cx),
            "w" if key.modifiers.secondary(cx) => window.remove_window(),
            "q" if key.modifiers.secondary(cx) => cx.quit(),
            "escape" => {
                // Leave a search first, so Escape there does not throw away the form.
                match &self.form {
                    Some(form) if !form.search.read(cx).text.is_empty() => {
                        form.search.update(cx, |search, _| search.text.clear())
                    }
                    _ => self.form = None,
                }
                cx.notify();
            }
            _ => return,
        }
        cx.stop_propagation();
    }

    fn render_project(&self, project: &Project, cx: &mut Context<Self>) -> AnyElement {
        let (id, removed) = (project.id, project.clone());
        let variants: Vec<_> = project.variants.iter().map(|v| store::label(project, v)).collect();
        div()
            .flex()
            .items_center()
            .gap_2()
            .p_3()
            .rounded_md()
            .bg(rgb(0x2a2a2a))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .child(text(format!("name-{id}"), project.name.clone()))
                    .child(
                        text(format!("active-{id}"), format!("Active: {}", store::active_label(project)))
                            .text_color(rgb(0x7fd18b)),
                    )
                    .child(muted(format!("base-{id}"), project.base.display().to_string()))
                    .child(muted(format!("variants-{id}"), variants.join(", "))),
            )
            .child(button(format!("edit-{id}"), "Edit", cx.listener(move |this, _, _, cx| this.edit(id, cx))))
            .child(button(
                format!("remove-{id}"),
                "Remove",
                cx.listener(move |this, _, _, cx| this.remove(&removed, cx)),
            ))
            .into_any_element()
    }

    fn render_list(&self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let projects = match &self.model.read(cx).store {
            Ok(store) => store.projects().to_vec(),
            Err(error) => return vec![alert(error.clone())],
        };
        let mut items: Vec<_> = projects.iter().map(|p| self.render_project(p, cx)).collect();
        if items.is_empty() {
            items.push(muted("empty", if cfg!(windows) { "Add a project, then switch its files from the icon near the clock." } else { "Add a project, then switch its files from the menu bar." }).into_any_element());
        }
        let add = button("add", "Add Project…", cx.listener(|this, _, _, cx| this.choose_folder(cx)));
        items.push(div().flex().child(add).into_any_element());
        items
    }

    fn render_file(&self, form: &Form, i: usize, file: &Path, cx: &mut Context<Self>) -> AnyElement {
        let name = form.shown_name(file);
        let is_base = form.base.as_deref() == Some(file);
        let is_variant = form.variants.iter().any(|v| v == file);
        let fixed_base = form.editing.is_some();
        let (base_file, variant_file) = (file.to_path_buf(), file.to_path_buf());
        let row = div().flex().items_center().gap_2().child(
            text(format!("file-{i}"), name.clone()).flex_1().min_w_0().truncate(),
        );
        if fixed_base && is_base {
            return row.child(muted("fixed-base", "Base file")).into_any_element();
        }
        row.when(!fixed_base, |row| {
            row.child(
                toggle(format!("base-{i}"), "Base", is_base, cx.listener(move |this, _, _, cx| {
                    this.form.iter_mut().for_each(|f| f.toggle_base(&base_file));
                    cx.notify();
                }))
                .aria_label(format!("Use {name} as base file")),
            )
        })
        .child(
            toggle(format!("variant-{i}"), "Variant", is_variant, cx.listener(move |this, _, _, cx| {
                this.form.iter_mut().for_each(|f| f.toggle_variant(&variant_file));
                cx.notify();
            }))
            .aria_label(format!("Use {name} as variant")),
        )
        .into_any_element()
    }

    fn render_form(&self, form: &Form, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let mut items = vec![
            text("title", if form.editing.is_some() { "Edit Project" } else { "Add Project" })
                .role(Role::Heading)
                .text_xl()
                .into_any_element(),
            muted("folder", form.folder.display().to_string()).into_any_element(),
            form.name.clone().into_any_element(),
        ];
        if form.editing.is_none() {
            let note = "Choose one base file, which gets replaced, and the variants to copy over it. \
                        The base file’s current contents become the original.";
            items.push(muted("note", note).into_any_element());
        }
        items.push(form.search.clone().into_any_element());
        let search = form.search.read(cx).text.clone();
        let mut files = form.files.iter().enumerate().filter(|(_, file)| form.matches(file, &search)).peekable();
        if files.peek().is_none() {
            items.push(muted("no-files", "No files found.").into_any_element());
        }
        items.extend(files.map(|(i, file)| self.render_file(form, i, file, cx)));
        items.push(
            div()
                .flex()
                .items_center()
                .gap_2()
                .child(button("other", "Choose Other File…", cx.listener(|this, _, _, cx| this.choose_files(cx))))
                .when(cfg!(target_os = "macos"), |row| row.child(muted("hint", "Cmd+Shift+. shows hidden files there.")))
                .into_any_element(),
        );
        items.extend(form.error.clone().map(alert));
        let cancel = cx.listener(|this, _: &ClickEvent, _, cx| {
            this.form = None;
            cx.notify();
        });
        items.push(
            div()
                .flex()
                .gap_2()
                .child(button("save", "Save", cx.listener(|this, _, _, cx| this.save(cx))).bg(rgb(0x2f6fe0)))
                .child(button("cancel", "Cancel", cancel))
                .into_any_element(),
        );
        items
    }
}

impl Render for Main {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let items = match &self.form {
            Some(form) => self.render_form(form, cx),
            None => self.render_list(cx),
        };
        div()
            .id("main")
            .role(Role::Application)
            .aria_label("EnvChanger")
            .track_focus(&self.focus)
            .on_key_down(cx.listener(Self::key_down))
            .size_full()
            .overflow_y_scroll()
            .flex()
            .flex_col()
            .gap_3()
            .p_4()
            .bg(rgb(0x1e1e1e))
            .text_color(rgb(0xf0f0f0))
            .text_sm()
            .children(items.into_iter().map(|item| div().flex_none().child(item)))
    }
}

type Element = gpui::Stateful<gpui::Div>;

/// Text that screen readers can read.
fn text(id: impl Into<SharedString>, text: impl Into<SharedString>) -> Element {
    let text = text.into();
    div().id(id.into()).role(Role::Label).aria_label(text.clone()).child(text)
}

fn muted(id: impl Into<SharedString>, content: impl Into<SharedString>) -> Element {
    text(id, content).text_color(rgb(0xa8a8a8)).text_xs()
}

fn alert(error: String) -> AnyElement {
    text("error", error).role(Role::Alert).text_color(rgb(0xff8a80)).into_any_element()
}

fn button(
    id: impl Into<SharedString>,
    label: &'static str,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Element {
    div()
        .id(id.into())
        .role(Role::Button)
        .aria_label(label)
        .focusable()
        .tab_stop(true)
        .flex_none()
        .px_3()
        .py_1()
        .rounded_md()
        .border_1()
        .border_color(rgb(0x555555))
        .bg(rgb(0x3a3a3a))
        .focus_visible(|s| s.border_color(rgb(0xffffff)))
        .cursor_pointer()
        .on_click(on_click)
        .child(label)
}

fn toggle(
    id: impl Into<SharedString>,
    label: &'static str,
    on: bool,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Element {
    button(id, label, on_click)
        .aria_toggled(if on { Toggled::True } else { Toggled::False })
        .when(on, |b| b.bg(rgb(0x2f6fe0)))
}

fn contains_ignoring_case(text: &str, search: &str) -> bool {
    text.to_lowercase().contains(&search.to_lowercase())
}

#[cfg(test)]
mod tests {
    use super::contains_ignoring_case;

    #[test]
    fn search_ignores_case() {
        assert!(contains_ignoring_case("Web.Config", "config"));
        assert!(contains_ignoring_case(".env.dev", "ENV"));
        assert!(contains_ignoring_case("readme", ""));
        assert!(!contains_ignoring_case("readme", "config"));
    }
}
