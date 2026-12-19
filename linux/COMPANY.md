# Linux company preview

This branch integrates the existing OpenProject and Nextcloud work with OpenBoard b682b3f. It uses the company's parent, estimate and time entries for both the task panel and OpenProject. The Linux Lab planning sidecar and its LNX search index stay separate.

## Try it with sample data

From this checkout, with GTK 4 development packages and Rust installed, run the following in a new shell. The temporary directories keep the board and service settings separate. Leave API and Nextcloud credentials empty for an offline demo.

```sh
(cd linux && cargo build --locked)
demo=$(mktemp -d)
export HOME="$demo" XDG_CONFIG_HOME="$demo/config" XDG_DATA_HOME="$demo/data"
export OPENBOARD_STORE="$demo/company.sqlite"
touch "$OPENBOARD_STORE"
linux/target/debug/openboard import samples/sample-data.json
dbus-run-session -- linux/target/debug/openboard
```

Use Modules → … → Archive module to hide a module from new assignments. Restore returns it to the sidebar. Existing assignments and pins survive archiving.

Use the project menu → Git repository to choose a local working tree. In a task, use Git → Show details and Save to link a commit. Clear the field and save to unlink. The database stores the resolved ID and date. OpenProject does not receive a Git path or commit from this integration. Exports include commit metadata.

## Before deployment

Close all older clients and make a verified backup of the store, including its SQLite side files, and the separate settings directory. Test a copy with isolated settings first. The new schema is version 24. Earlier company builds cannot reopen an upgraded database. Keep an untouched backup for rollback. JSON exports alone do not preserve the remote mapping tables, local working tree paths or credentials.

Only connect to a live OpenProject instance when ready for two-way changes. The existing sync worker starts automatically with saved settings. A demo copy must not share the team's credentials. The offline tests use a simulated OpenProject server. Check the actual server's workflow and Nextcloud login in staging before distributing this preview.
