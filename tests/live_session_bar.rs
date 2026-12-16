mod common;

use common::{Harness, Sessions};
use gpui::{
    Modifiers, MouseButton, MouseDownEvent, MouseUpEvent, PlatformInput, ScrollDelta, ScrollEvent,
    ScrollSource, TouchPhase, point, px,
};
use rexia::settings::{AnimationStyle, SidebarBehavior, SidebarEdge};
use serde_json::{Value, json};

fn click(h: &mut Harness, key: &str) {
    let at = h.wait_ui(key, |ws| ws.element_bounds(key)).center();
    h.input(PlatformInput::MouseDown(MouseDownEvent {
        position: at,
        button: MouseButton::Left,
        modifiers: Modifiers::default(),
        click_count: 1,
        first_mouse: false,
    }));
    h.input(PlatformInput::MouseUp(MouseUpEvent {
        position: at,
        button: MouseButton::Left,
        modifiers: Modifiers::default(),
        click_count: 1,
    }));
    h.pump();
}

#[test]
fn bottom_menu_switches_sessions_and_shows_only_their_tabs() {
    let Some(address) = common::server() else {
        return;
    };
    let control = common::connect(&address);
    let mut sessions = Sessions::create(&control, "bar-Workshop");
    sessions.add("bar-Research");
    sessions.add("bar-Notes");
    let mut settings = common::test_settings(&address, &sessions.ids[0]);
    settings.interface.sidebar_edge = SidebarEdge::Bottom;
    settings.interface.sidebar_behavior = SidebarBehavior::Always;
    settings.interface.animation = AnimationStyle::Off;
    let mut h = Harness::open_with(settings, 1280., 800.);
    h.wait("the first session", |m| {
        (m.selected.as_ref() == Some(&sessions.ids[0]) && m.view().is_some()).then_some(())
    });
    h.run("client.tab.new", Value::Null);
    h.wait("two Workshop tabs", |m| {
        (m.view()?.windows.len() == 2).then_some(())
    });
    for selected in &sessions.ids {
        click(&mut h, "tab-strip-session");
        for session in &sessions.ids {
            h.wait_ui("a session menu row", |ws| {
                ws.element_bounds(&format!("session-menu:test:{session}"))
            });
        }
        click(&mut h, &format!("session-menu:test:{selected}"));
        h.wait("the selected session", |m| {
            (m.selected.as_ref() == Some(selected) && m.view().is_some()).then_some(())
        });
        h.wait_ui("only the selected session's tabs", |ws| {
            let model = ws.model();
            let mut visible = 0;
            for (session, view) in &model.views {
                for tab in &view.windows {
                    let bounds = ws.element_bounds(&format!("side-tab:{}", tab.id()));
                    if session == selected {
                        bounds?;
                        visible += 1;
                    } else if bounds.is_some() {
                        return None;
                    }
                }
            }
            (visible > 0).then_some(())
        });
        assert!(h.workspace(|ws| {
            sessions.ids.iter().all(|session| {
                ws.element_bounds(&format!("session-menu:test:{session}"))
                    .is_none()
            })
        }));
    }
    click(&mut h, "tab-strip-session");
    h.press("escape");
    assert!(h.workspace(|ws| {
        sessions.ids.iter().all(|session| {
            ws.element_bounds(&format!("session-menu:test:{session}"))
                .is_none()
        })
    }));
    click(&mut h, "tab-strip-session");
    h.run("session.select", json!({"session_id": sessions.ids[0]}));
    h.wait("the session selected by an action", |model| {
        (model.selected.as_ref() == Some(&sessions.ids[0])).then_some(())
    });
    assert_menu_closed(&mut h);
    for action in ["client.sidebar.toggle", "client.tab_style.toggle"] {
        click(&mut h, "tab-strip-session");
        h.run(action, Value::Null);
        h.run(action, Value::Null);
        assert_menu_closed(&mut h);
    }
    click(&mut h, "tab-strip-session");
    h.run("client.palette.toggle", Value::Null);
    h.wait_ui("the command palette", |ws| ws.list_kind());
    assert_menu_closed(&mut h);
    h.press("escape");
    assert!(h.workspace(|ws| ws.list_kind().is_none()));
    click(&mut h, "tab-strip-session");
    click(&mut h, "session-menu-add-host");
    h.wait_ui("the add host dialog", |ws| ws.has_dialog().then_some(()));
    assert_menu_closed(&mut h);
    h.press("escape");
    click(&mut h, "tab-strip-session");
    click(&mut h, "session-menu-new-session");
    let created = h.wait("the new session", |model| {
        let id = model.selected.as_ref()?;
        (!sessions.ids.contains(id) && model.view().is_some()).then(|| id.clone())
    });
    sessions.track(created);
    assert_menu_closed(&mut h);
    change_settings(&mut h, |settings| {
        settings.interface.sidebar_behavior = SidebarBehavior::Hover;
    });
    h.run("client.sidebar.toggle", Value::Null);
    h.wait_ui("the floating sidebar", |ws| {
        ws.sidebar_revealed().then_some(())
    });
    click(&mut h, "tab-strip-session");
    h.run("client.sidebar.toggle", Value::Null);
    h.run("client.sidebar.toggle", Value::Null);
    assert_menu_closed(&mut h);
}

fn assert_menu_closed(h: &mut Harness) {
    h.wait_ui("the closed session menu", |ws| {
        ws.element_bounds("session-menu-new-session")
            .is_none()
            .then_some(())
    });
}

#[test]
fn bottom_many_tabs_scroll_select_and_add() {
    let Some(address) = common::server() else {
        return;
    };
    let sessions = Sessions::create(&common::connect(&address), "bar-Many-tabs");
    let mut settings = common::test_settings(&address, &sessions.ids[0]);
    settings.interface.sidebar_edge = SidebarEdge::Bottom;
    settings.interface.sidebar_behavior = SidebarBehavior::Always;
    settings.interface.animation = AnimationStyle::Off;
    let mut h = Harness::open_with(settings, 1280., 800.);
    h.wait("the many-tab session", |model| {
        (model.selected.as_ref() == Some(&sessions.ids[0]) && model.view().is_some()).then_some(())
    });
    for count in 2..=18 {
        h.run("client.tab.new", Value::Null);
        h.wait("the added tab", |model| {
            (model.view()?.windows.len() == count).then_some(())
        });
    }
    let last = h.wait("the last tab", |model| {
        Some(model.view()?.windows.last()?.id().to_owned())
    });
    let first = h.wait("the first tab", |model| {
        Some(model.view()?.windows.first()?.id().to_owned())
    });
    click(&mut h, &format!("side-tab:{first}"));
    h.wait("the selected first tab", |model| {
        (model.view()?.active_window()?.id() == first).then_some(())
    });
    let key = format!("side-tab:{last}");
    let strip = h.wait_ui("the bounded bottom strip", |ws| {
        let strip = ws.element_bounds("tab-strip")?;
        (strip.right() <= px(1280.)).then_some(strip)
    });
    let before = h.wait_ui("the last tab outside the strip", |ws| {
        let tab = ws.element_bounds(&key)?;
        (tab.left() >= strip.right()).then_some(tab)
    });
    h.input(PlatformInput::Scroll(ScrollEvent {
        position: point(strip.right() - px(40.), strip.center().y),
        delta: ScrollDelta::Pixels(point(px(-10000.), px(0.))),
        modifiers: Modifiers {
            alt: true,
            ..Modifiers::default()
        },
        touch_phase: TouchPhase::Moved,
        source: ScrollSource::Pointer,
    }));
    h.wait_ui("the last tab and add button inside the strip", |ws| {
        let tab = ws.element_bounds(&key)?;
        let add = ws.element_bounds("tab-strip-new-tab")?;
        (tab.left() < before.left()
            && tab.left() >= strip.left()
            && tab.right() <= strip.right()
            && add.right() <= strip.right())
        .then_some(())
    });
    click(&mut h, &key);
    h.wait("the selected last tab", |model| {
        (model.view()?.active_window()?.id() == last).then_some(())
    });
    h.screenshot("session-many-tabs");
    click(&mut h, "tab-strip-new-tab");
    h.wait("a tab added with the visible button", |model| {
        (model.view()?.windows.len() == 19).then_some(())
    });
}

#[test]
fn bottom_many_sessions_keep_row_heights_and_scroll_to_the_last_row() {
    if common::server().is_none() {
        return;
    }
    let server = DisposableServer::start();
    let address = server.address();
    let mut sessions = Sessions::create(&common::connect(&address), "Workshop");
    for label in [
        "Research", "Notes", "Design", "Build", "Tests", "Docs", "Review", "Release",
    ] {
        sessions.add(label);
    }
    let mut settings = common::test_settings(&address, &sessions.ids[0]);
    settings.hosts[0].label = "Demo host".into();
    settings.interface.sidebar_edge = SidebarEdge::Bottom;
    settings.interface.sidebar_behavior = SidebarBehavior::Always;
    settings.interface.animation = AnimationStyle::Off;
    let mut h = Harness::open_with(settings, 1280., 800.);
    h.wait("the first session", |model| {
        (model.selected.as_ref() == Some(&sessions.ids[0]) && model.view().is_some()).then_some(())
    });
    click(&mut h, "tab-strip-session");
    let keys: Vec<_> = sessions
        .ids
        .iter()
        .map(|id| format!("session-menu:test:{id}"))
        .collect();
    let rows = h.wait_ui("nine session rows at their design height", |ws| {
        keys.iter()
            .map(|key| ws.element_bounds(key))
            .collect::<Option<Vec<_>>>()
    });
    for row in &rows {
        assert_eq!(row.size.height, px(48.));
    }
    for key in ["session-menu-new-session", "session-menu-add-host"] {
        assert_eq!(
            h.workspace(|ws| ws.element_bounds(key).unwrap().size.height),
            px(28.)
        );
    }
    let first = *rows.iter().min_by_key(|row| row.top()).unwrap();
    let last = *rows.iter().max_by_key(|row| row.top()).unwrap();
    assert!(last.bottom() > first.top() + px(360.));
    h.screenshot("session-menu-many-top");
    h.input(PlatformInput::Scroll(ScrollEvent {
        position: first.center(),
        delta: ScrollDelta::Pixels(point(px(0.), px(-10000.))),
        modifiers: Modifiers::default(),
        touch_phase: TouchPhase::Moved,
        source: ScrollSource::Pointer,
    }));
    h.wait_ui("the last session and both actions inside the menu", |ws| {
        let rows = keys
            .iter()
            .map(|key| ws.element_bounds(key))
            .collect::<Option<Vec<_>>>()?;
        let last_visible = rows.iter().max_by_key(|row| row.top())?;
        let new = ws.element_bounds("session-menu-new-session")?;
        let add = ws.element_bounds("session-menu-add-host")?;
        (rows.iter().all(|row| row.size.height == px(48.))
            && last_visible.top() >= first.top()
            && last_visible.bottom() < last.bottom()
            && add.bottom() <= first.top() + px(360.)
            && new.size.height == px(28.)
            && add.size.height == px(28.))
        .then_some(())
    });
    h.screenshot("session-menu-many-bottom");
    let last_key = keys[rows
        .iter()
        .enumerate()
        .max_by_key(|(_, row)| row.top())
        .unwrap()
        .0]
        .clone();
    click(&mut h, &last_key);
    let last_id = last_key.strip_prefix("session-menu:test:").unwrap();
    h.wait(
        "the last session selected from the scrolled menu",
        |model| (model.selected.as_deref() == Some(last_id)).then_some(()),
    );
}

struct DisposableServer {
    process: std::process::Child,
    directory: tempfile::TempDir,
}

impl DisposableServer {
    fn start() -> Self {
        let directory = tempfile::tempdir().unwrap();
        let process = std::process::Command::new("rex")
            .args(["server", "run", "--listen"])
            .arg(directory.path().join("server.sock"))
            .arg("--state-dir")
            .arg(directory.path().join("state"))
            .arg("--restore=false")
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .spawn()
            .unwrap();
        let server = Self { process, directory };
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
        while !server.directory.path().join("server.sock").exists() {
            assert!(std::time::Instant::now() < deadline, "server did not start");
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        server
    }

    fn address(&self) -> String {
        self.directory
            .path()
            .join("server.sock")
            .display()
            .to_string()
    }
}

impl Drop for DisposableServer {
    fn drop(&mut self) {
        let _ = self.process.kill();
        let _ = self.process.wait();
    }
}

#[test]
fn bottom_menu_switches_hosts_and_marks_only_the_active_session() {
    if common::server().is_none() {
        return;
    }
    let first_server = DisposableServer::start();
    let mut second_server = DisposableServer::start();
    let first = Sessions::create(&common::connect(&first_server.address()), "Shared session");
    let second = Sessions::create(&common::connect(&second_server.address()), "Shared session");
    let mut settings = common::test_settings(&first_server.address(), &first.ids[0]);
    settings.hosts[0].label =
        "Demo host with a very long shared label that needs truncation".into();
    settings.hosts.push(rexia::settings::HostConfig {
        id: "other".into(),
        label: settings.hosts[0].label.clone(),
        endpoint: second_server.address(),
    });
    settings.interface.sidebar_edge = SidebarEdge::Bottom;
    settings.interface.sidebar_behavior = SidebarBehavior::Always;
    settings.interface.animation = AnimationStyle::Off;
    let mut h = Harness::open_with(settings, 1280., 800.);
    h.wait("the first host's session", |model| {
        (model.selected.as_ref() == Some(&first.ids[0]) && model.view().is_some()).then_some(())
    });
    let first_key = format!("session-menu:test:{}", first.ids[0]);
    let second_key = format!("session-menu:other:{}", second.ids[0]);
    for (host, session, selected_key, other_key) in [
        ("other", &second.ids[0], &second_key, &first_key),
        ("test", &first.ids[0], &first_key, &second_key),
    ] {
        click(&mut h, "tab-strip-session");
        h.wait_ui("both hosts in the menu", |ws| {
            ws.element_bounds(&first_key)?;
            ws.element_bounds(&second_key)
        });
        assert!(h.workspace(|ws| {
            ws.element_bounds(&format!("{other_key}:selected"))
                .is_some()
                && ws
                    .element_bounds(&format!("{selected_key}:selected"))
                    .is_none()
        }));
        click(&mut h, selected_key);
        h.wait_ui("the selected host and session", |ws| {
            let model = ws.model();
            (ws.host().config.id == host
                && model.selected.as_ref() == Some(session)
                && model.view().is_some())
            .then_some(())
        });
        click(&mut h, "tab-strip-session");
        h.wait_ui("the selected mark on the active host", |ws| {
            ws.element_bounds(&format!("{selected_key}:selected"))
        });
        assert!(h.workspace(|ws| {
            ws.element_bounds(&format!("{other_key}:selected"))
                .is_none()
        }));
        h.press("escape");
    }
    change_settings(&mut h, |settings| {
        settings.sidebar.selected_hosts = Some(["test".into()].into());
    });
    click(&mut h, "tab-strip-session");
    assert!(h.workspace(|ws| ws.element_bounds(&first_key).is_some()));
    assert!(h.workspace(|ws| ws.element_bounds(&second_key).is_none()));
    h.press("escape");
    change_settings(&mut h, |settings| settings.sidebar.selected_hosts = None);
    second_server.process.kill().unwrap();
    second_server.process.wait().unwrap();
    click(&mut h, "tab-strip-session");
    h.wait_ui("the disconnected host row", |ws| {
        ws.element_bounds(&format!("{second_key}:disconnected"))
    });
    h.screenshot("session-menu-long-disconnected-host");
    click(&mut h, &second_key);
    assert!(h.workspace(|ws| ws.host().config.id == "test"));
    assert!(h.workspace(|ws| ws.model().selected.as_ref() == Some(&first.ids[0])));
    change_settings(&mut h, |settings| settings.sidebar.online_only = true);
    h.wait_ui("only online hosts", |ws| {
        (ws.element_bounds(&first_key).is_some() && ws.element_bounds(&second_key).is_none())
            .then_some(())
    });
}

fn change_settings(h: &mut Harness, change: impl FnOnce(&mut rexia::settings::Settings)) {
    let window = h.window;
    h.cx.update(|cx| {
        window
            .update(cx, |ws, _, cx| {
                change(&mut ws.settings);
                cx.notify();
            })
            .unwrap();
    });
    h.pump();
}
