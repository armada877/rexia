mod common;

use common::{Harness, Sessions};
use gpui::{Modifiers, MouseButton, MouseDownEvent, MouseUpEvent, PlatformInput};
use rexia::settings::{SidebarBehavior, SidebarEdge};
use serde_json::Value;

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
                ws.element_bounds(&format!("session-menu:{session}"))
            });
        }
        click(&mut h, &format!("session-menu:{selected}"));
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
                ws.element_bounds(&format!("session-menu:{session}"))
                    .is_none()
            })
        }));
    }
    click(&mut h, "tab-strip-session");
    h.press("escape");
    assert!(h.workspace(|ws| {
        sessions.ids.iter().all(|session| {
            ws.element_bounds(&format!("session-menu:{session}"))
                .is_none()
        })
    }));
}
