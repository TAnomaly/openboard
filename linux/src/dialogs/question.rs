//! Review a connector's persisted question without starting a scheduler.
use gtk::prelude::*;
use gtk::{gio, glib};
use gtk4 as gtk;
use openboard_core::connector::app::{ConnectorHub, ConnectorInfo};
use std::sync::Arc;

fn current(hub: &ConnectorHub, id: &str) -> Result<ConnectorInfo, String> {
    hub.list()
        .map_err(|e| e.to_string())?
        .into_iter()
        .find(|item| item.id == id)
        .ok_or_else(|| "Connector no longer installed.".into())
}

fn ready(item: &ConnectorInfo) -> bool {
    item.enabled && item.missing.is_empty() && !item.running
}

pub(super) fn render(info: &ConnectorInfo, button: &gtk::Button, status: &gtk::Label) {
    button.set_label(if info.question.is_some() { "Review…" } else { "Run now" });
    button.set_sensitive(ready(info) && (info.mode != "always" || info.question.is_some()));
    if let Some(q) = &info.question {
        status.set_text(&q.title);
        status.set_visible(true);
    }
}

pub(super) fn refresh(hub: &ConnectorHub, id: &str, button: &gtk::Button, status: &gtk::Label) {
    match current(hub, id) {
        Ok(info) => render(&info, button, status),
        Err(e) => {
            button.set_sensitive(false);
            status.set_text(&e);
            status.set_visible(true);
        }
    }
}

fn unchanged(shown: &ConnectorInfo, latest: &ConnectorInfo) -> bool {
    ready(latest)
        && latest.id == shown.id
        && latest.version == shown.version
        && latest.last_run == shown.last_run
        && latest.question == shown.question
}

async fn review(parent: &gtk::Window, hub: Arc<ConnectorHub>, info: ConnectorInfo) -> Result<String, String> {
    let Some(q) = &info.question else { return Err("Question already handled.".into()) };
    let mut labels = vec!["Decide later"];
    labels.extend(q.choices.iter().map(|choice| choice.label.as_str()));
    let dialog = gtk::AlertDialog::builder()
        .message(&info.name)
        .detail(format!("{}\n{}", q.title, q.message))
        .buttons(labels)
        .cancel_button(0)
        .default_button(0)
        .modal(true)
        .build();
    let answer = dialog.choose_future(Some(parent)).await.unwrap_or(0);
    if answer <= 0 {
        return Ok(q.title.clone());
    }
    let choice = &q.choices[answer as usize - 1];
    if choice.destructive {
        let confirm = gtk::AlertDialog::builder()
            .message("Confirm destructive action")
            .detail(format!("{} — {}\n{}", info.name, choice.label, q.message))
            .buttons(["Cancel", "Confirm"])
            .cancel_button(0)
            .default_button(0)
            .modal(true)
            .build();
        if confirm.choose_future(Some(parent)).await != Ok(1) {
            return Ok(q.title.clone());
        }
    }
    let action = choice.action.clone();
    gio::spawn_blocking(move || {
        let latest = current(&hub, &info.id)?;
        if !unchanged(&info, &latest) {
            return Err("Question changed. Review it again.".into());
        }
        let result = hub.run_action(info.id, action, None).map_err(|e| e.to_string())?;
        if result.ok { Ok("Completed".into()) } else { Err("Action failed. Check the connector log.".into()) }
    })
    .await
    .map_err(|_| "Could not run action.".to_string())?
}

pub(super) fn handle(hub: &Arc<ConnectorHub>, id: &str, button: &gtk::Button, status: &gtk::Label) -> bool {
    let info = match current(hub, id) {
        Ok(info) => info,
        Err(e) => {
            status.set_text(&e);
            return true;
        }
    };
    if !ready(&info) || info.question.is_some() != (button.label().as_deref() == Some("Review…")) {
        status.set_text("Connector changed. Review its state.");
        refresh(hub, id, button, status);
        return true;
    }
    if info.question.is_none() {
        return info.mode == "always";
    }
    let Some(parent) = button.root().and_downcast::<gtk::Window>() else { return true };
    button.set_sensitive(false);
    let (hub, id, button, status) = (hub.clone(), id.to_owned(), button.clone(), status.clone());
    glib::spawn_future_local(async move {
        let text = review(&parent, hub.clone(), info).await.unwrap_or_else(|e| e);
        refresh(&hub, &id, &button, &status);
        status.set_text(&text);
    });
    true
}
