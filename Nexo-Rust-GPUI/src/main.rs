use gpui::{
    App, Bounds, Context, FocusHandle, KeyDownEvent, Render, Window, WindowBounds, WindowOptions,
    div, prelude::*, px, rgb, size,
};
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use std::{
    env, fs,
    path::{Path, PathBuf},
};
use windows::{
    Win32::{
        Foundation::{HWND, LPARAM, WPARAM},
        UI::{
            Input::KeyboardAndMouse::ReleaseCapture,
            Shell::ShellExecuteW,
            WindowsAndMessaging::{HTCAPTION, SW_SHOWNORMAL, SendMessageW, WM_NCLBUTTONDOWN},
        },
    },
    core::HSTRING,
};

// Nuevos módulos
pub mod audio;
use audio::AudioManager;

#[derive(Clone)]
struct Shortcut {
    name: String,
    path: PathBuf,
}

struct NexoMenu {
    focus: FocusHandle,
    query: String,
    apps: Vec<Shortcut>,
    audio_manager: AudioManager,
}

impl NexoMenu {
    fn new(focus: FocusHandle, apps: Vec<Shortcut>) -> Self {
        Self {
            focus,
            query: String::new(),
            apps,
            audio_manager: AudioManager::new(),
        }
    }
}

impl Render for NexoMenu {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let query = self.query.to_lowercase();
        let apps = self
            .apps
            .iter()
            .filter(|app| query.is_empty() || app.name.to_lowercase().contains(&query))
            .take(12)
            .cloned()
            .collect::<Vec<_>>();
        let app_grid = if apps.is_empty() {
            div()
                .text_sm()
                .text_color(rgb(0xaeb4c0))
                .child("No hay accesos directos que coincidan")
        } else {
            div()
                .flex()
                .flex_wrap()
                .gap_3()
                .children(apps.into_iter().enumerate().map(|(index, app)| {
                    let icon = app.name.chars().next().unwrap_or('•').to_string();
                    let name = app.name.clone();
                    let path = app.path.clone();
                    div()
                        .id(("app", index))
                        .flex()
                        .flex_col()
                        .items_center()
                        .justify_center()
                        .gap_2()
                        .w(px(124.))
                        .h(px(112.))
                        .rounded_xl()
                        .bg(rgb(0x20242b))
                        .child(
                            div()
                                .flex()
                                .size_12()
                                .items_center()
                                .justify_center()
                                .rounded_xl()
                                .bg(rgb(0x303642))
                                .text_xl()
                                .child(icon),
                        )
                        .child(div().text_sm().child(name))
                        .on_click(cx.listener(move |_, _, _, _| open_shortcut(&path)))
                }))
        };

        // Actualizamos los datos de audio
        self.audio_manager.update_sessions();
        let sessions = self.audio_manager.get_sessions();

        div()
            .track_focus(&self.focus)
            .on_mouse_down(
                gpui::MouseButton::Left,
                cx.listener(|this, _, window, _| window.focus(&this.focus)),
            )
            .on_key_down(cx.listener(|this, event: &KeyDownEvent, _window, cx| {
                if event.keystroke.key == "backspace" {
                    this.query.pop();
                } else if event.keystroke.key == "escape" {
                    this.query.clear();
                } else if event.keystroke.key == "enter" {
                    if let Some(app) = this.apps.iter().find(|app| {
                        this.query.is_empty()
                            || app.name.to_lowercase().contains(&this.query.to_lowercase())
                    }) {
                        open_shortcut(&app.path);
                    }
                } else if !event.keystroke.modifiers.control && !event.keystroke.modifiers.platform
                {
                    if let Some(text) = &event.keystroke.key_char {
                        this.query.push_str(text);
                    }
                }
                cx.notify();
            }))
            .flex()
            .flex_col()
            .size_full()
            .gap_5()
            .p_6()
            .bg(rgb(0x17191e))
            .text_color(rgb(0xf4f5f7))
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .on_mouse_down(
                        gpui::MouseButton::Left,
                        cx.listener(|_, _, window, _| begin_window_move(window)),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_1()
                            .child(
                                div()
                                    .text_2xl()
                                    .font_weight(gpui::FontWeight::SEMIBOLD)
                                    .child("Buenas tardes"),
                            )
                            .child(
                                div()
                                    .text_sm()
                                    .text_color(rgb(0xaeb4c0))
                                    .child("Tus aplicaciones, a mano"),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .child(
                                div()
                                    .flex()
                                    .size_10()
                                    .items_center()
                                    .justify_center()
                                    .rounded_full()
                                    .bg(rgb(0x303642))
                                    .text_sm()
                                    .child("V"),
                            )
                            .child(
                                div()
                                    .id("close-window")
                                    .flex()
                                    .size_10()
                                    .items_center()
                                    .justify_center()
                                    .rounded_full()
                                    .bg(rgb(0x303642))
                                    .text_lg()
                                    .child("×")
                                    .on_click(cx.listener(|_, _, _, cx| cx.quit())),
                            ),
                    ),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_3()
                    .w_full()
                    .px_4()
                    .py_3()
                    .rounded_xl()
                    .bg(rgb(0x252932))
                    .text_color(rgb(0xb9c0cc))
                    .child("⌕")
                    .child(if self.query.is_empty() {
                        "Buscar aplicaciones, archivos y ajustes".to_string()
                    } else {
                        self.query.clone()
                    }),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .text_lg()
                            .font_weight(gpui::FontWeight::MEDIUM)
                            .child("Aplicaciones"),
                    )
                    .child(
                        div()
                            .text_sm()
                            .text_color(rgb(0xaeb4c0))
                            .child(format!("{} instaladas", self.apps.len())),
                    ),
            )
            .child(app_grid)
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_3()
                    .child(
                        div()
                            .text_lg()
                            .font_weight(gpui::FontWeight::MEDIUM)
                            .child("Acceso rápido"),
                    )
                    .child(
                        div().flex().gap_3().children(
                            [
                                ("◖", "Volumen", "68%"),
                                ("☼", "Brillo", "Automático"),
                                ("♫", "Reproduciendo", "Sin actividad"),
                            ]
                            .into_iter()
                            .map(|(icon, title, detail)| {
                                div()
                                    .flex()
                                    .flex_col()
                                    .gap_2()
                                    .flex_1()
                                    .p_4()
                                    .rounded_xl()
                                    .bg(rgb(0x20242b))
                                    .child(
                                        div()
                                            .flex()
                                            .items_center()
                                            .gap_2()
                                            .child(icon)
                                            .child(title),
                                    )
                                    .child(div().text_sm().text_color(rgb(0xaeb4c0)).child(detail))
                            }),
                        ),
                    ),
            )
            .child(div().flex_1())
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .border_t_1()
                    .border_color(rgb(0x30343d))
                    .pt_4()
                    .text_sm()
                    .text_color(rgb(0xaeb4c.c0))
                    .child("Inicio")
                    .child("⏻"),
            )
    }
}

fn main() {
    let apps = scan_shortcuts();
    gpui::Application::new().run(|cx: &mut App| {
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(Bounds::centered(
                    None,
                    size(px(880.), px(780.)),
                    cx,
                ))),
                titlebar: Some(gpui::TitlebarOptions {
                    title: Some("Nexo".into()),
                    appears_transparent: true,
                    ..Default::default()
                }),
                is_resizable: false,
                is_minimizable: false,
                ..Default::default()
            },
            |window, cx| {
                let focus = cx.focus_handle();
                window.focus(&focus);
                let apps = apps.clone();
                cx.new(|_| NexoMenu::new(focus, apps))
            },
        )
        .expect("no se pudo abrir la ventana GPUI");
        cx.activate(true);
    });
}

fn scan_shortcuts() -> Vec<Shortcut> {
    let mut roots = Vec::new();
    if let Some(appdata) = env::var_os("APPDATA") {
        roots.push(PathBuf::from(appdata).join("Microsoft/Windows/Start Menu/Programs"));
    }
    if let Some(program_data) = env::var_os("PROGRAMDATA") {
        roots.push(PathBuf::from(program_data).join("Microsoft/Windows/Start Menu/Programs"));
    }

    let mut apps = Vec::new();
    for root in roots {
        scan_folder(&root, &mut apps);
    }
    apps.sort_by_key(|app| app.name.to_lowercase());
    let mut seen = std::collections::HashSet::new();
    apps.retain(|app| seen.insert(app.name.to_lowercase()));
    apps
}

fn scan_folder(folder: &Path, apps: &mut Vec<Shortcut>) {
    let Ok(entries) = fs::read_dir(folder) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let Ok(kind) = entry.file_type() else {
            continue;
        };
        if kind.is_dir() {
            scan_folder(&path, apps);
        } else if kind.is_file()
            && path
                .extension()
                .is_some_and(|ext| ext.eq_ignore_ascii_case("lnk"))
        {
            let name = path
                .file_stem()
                .and_then(|name| name.to_str())
                .unwrap_or_default()
                .trim()
                .to_string();
            if !name.is_empty() {
                apps.push(Shortcut { name, path });
            }
        }
    }
}

fn open_shortcut(path: &Path) {
    let verb = HSTRING::from("open");
    let target = HSTRING::from(path.to_string_lossy().as_ref());
    unsafe {
        ShellExecuteW(None, &verb, &target, None, None, SW_SHOWNORMAL);
    }
}

fn begin_window_move(window: &mut Window) {
    let Ok(handle) = HasWindowHandle::window_handle(window) else {
        return;
    };
    let RawWindowHandle::Win32(handle) = handle.as_raw() else {
        return;
    };
    let hwnd = HWND(handle.hwnd.get() as *mut _);
    unsafe {
        let _ = ReleaseCapture();
        SendMessageW(
            hwnd,
            WM_NCLBUTTONDOWN,
            Some(WPARAM(HTCAPTION as usize)),
            Some(LPARAM(0)),
        );
    }
}
