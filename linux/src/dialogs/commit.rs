use super::{A, buttons, modal};
use gtk::prelude::*;
use gtk::{gio, glib};
use gtk4 as gtk;
use openboard_core::TaskItem;

pub(crate) fn show(app: &A, task: &TaskItem) {
    let (window, body) = modal(app, "Git commit", 600);
    let entry = gtk::Entry::builder()
        .placeholder_text("Commit ID (at least 4 hexadecimal characters)")
        .text(task.commit_id.as_deref().unwrap_or_default())
        .build();
    body.append(&entry);
    let hint = gtk::Label::builder()
        .xalign(0.0)
        .wrap(true)
        .max_width_chars(68)
        .label("Link a local repository in the project menu. Clear the ID and save to unlink.")
        .build();
    body.append(&hint);
    let preview = gtk::TextView::builder().monospace(true).editable(false).wrap_mode(gtk::WrapMode::WordChar).build();
    body.append(&gtk::ScrolledWindow::builder().min_content_height(250).child(&preview).build());
    let github = gtk::LinkButton::with_label("", "Open on GitHub");
    github.set_visible(false);
    body.append(&github);
    let clear = github.clone();
    let buffer = preview.buffer();
    entry.connect_changed(move |_| {
        clear.set_visible(false);
        buffer.set_text("");
    });
    let (store, pid, field, output) = (app.store.clone(), task.project_id.clone(), entry.clone(), preview.clone());
    let check = crate::ui::text_button("Show details", "pill", move || {
        let id = field.text().trim().to_owned();
        if id.is_empty() {
            return;
        }
        let (store, pid, field, output, link) =
            (store.clone(), pid.clone(), field.clone(), output.clone(), github.clone());
        output.buffer().set_text("Reading commit…");
        link.set_visible(false);
        glib::spawn_future_local(async move {
            let requested = id.clone();
            let result = gio::spawn_blocking(move || store.commit_details(pid, id)).await;
            if field.text().trim() != requested {
                return;
            }
            match result {
                Ok(Ok(details)) => {
                    output.buffer().set_text(&format!("{}\n{}\n{}", details.repository, details.id, details.text));
                    if let Some(url) = details.github_url {
                        link.set_uri(&url);
                        link.set_visible(true);
                    }
                }
                Ok(Err(e)) => output.buffer().set_text(&e.to_string()),
                Err(_) => output.buffer().set_text("Failed to read commit."),
            }
        });
    });
    body.append(&check);
    let (a, base, weak) = (app.clone(), task.clone(), window.downgrade());
    body.append(&buttons(&window, "Save", move || {
        let Some(win) = weak.upgrade() else { return };
        let commit = entry.text().trim().to_owned();
        if commit == base.commit_id.as_deref().unwrap_or_default() {
            win.close();
            return;
        }
        if !win.is_sensitive() {
            return;
        }
        win.set_sensitive(false);
        win.set_deletable(false);
        let (a, base, hint) = (a.clone(), base.clone(), hint.clone());
        glib::spawn_future_local(async move {
            let store = a.store.clone();
            let result = gio::spawn_blocking(move || {
                let edited =
                    TaskItem { commit_id: (!commit.is_empty()).then_some(commit), commit_date: None, ..base.clone() };
                store.update_task_from(base, edited)
            })
            .await;
            win.set_sensitive(true);
            win.set_deletable(true);
            match result {
                Ok(Ok(_)) => {
                    win.close();
                    a.refresh();
                }
                Ok(Err(e)) => hint.set_text(&e.to_string()),
                Err(_) => hint.set_text("Failed to save commit."),
            }
        });
    }));
    window.present();
    if task.commit_id.is_some() {
        check.emit_clicked();
    }
}
