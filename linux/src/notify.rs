//! Desktop notifications: once a day, what is overdue or due today; and what OpenProject sync
//! brought in or needs a look. Clicking one brings the window forward.

use gtk::gio;
use gtk::prelude::*;
use gtk4 as gtk;
use openboard_core::TaskStatus;

use crate::{A, ui};

pub fn send(app: &A, id: &str, title: &str, body: &str) {
    let note = gio::Notification::new(title);
    if !body.is_empty() {
        note.set_body(Some(body));
    }
    if let Some(application) = app.win.application() {
        application.send_notification(Some(id), &note);
    }
}

/// The first call each day sends one summary of open work items that are overdue or due today.
pub fn due_digest(app: &A) {
    let today = ui::today();
    if app.st.borrow().notified == today {
        return;
    }
    let (mut overdue, mut due_today, mut lines) = (0, 0, Vec::new());
    for project in app.store.projects(false).unwrap_or_default() {
        for task in app.store.tasks(project.id.clone()).unwrap_or_default() {
            let Some(due) = task.due_date.as_deref() else { continue };
            if task.status == TaskStatus::Done || task.archived_at.is_some() || due > today.as_str() {
                continue;
            }
            if due < today.as_str() {
                overdue += 1
            } else {
                due_today += 1
            }
            lines.push(format!("{}-{}  {}", project.key, task.number, task.title));
        }
    }
    app.st.borrow_mut().notified = today;
    app.save_settings();
    if let Some(title) = digest_title(due_today, overdue) {
        let more = lines.len().saturating_sub(4);
        lines.truncate(4);
        if more > 0 {
            lines.push(format!("and {more} more"));
        }
        send(app, "due", &title, &lines.join("\n"));
    }
}

fn digest_title(due_today: usize, overdue: usize) -> Option<String> {
    let items = |n: usize| if n == 1 { "1 work item".to_string() } else { format!("{n} work items") };
    match (due_today, overdue) {
        (0, 0) => None,
        (d, 0) => Some(format!("{} due today", items(d))),
        (0, o) => Some(format!("{} overdue", items(o))),
        (d, o) => Some(format!("{} due today, {o} overdue", items(d))),
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn digest_titles() {
        assert_eq!(super::digest_title(0, 0), None);
        assert_eq!(super::digest_title(1, 0).unwrap(), "1 work item due today");
        assert_eq!(super::digest_title(0, 3).unwrap(), "3 work items overdue");
        assert_eq!(super::digest_title(2, 1).unwrap(), "2 work items due today, 1 overdue");
    }
}
