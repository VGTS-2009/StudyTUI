# utils plugins

## utils/backup
Daily copy of data.json.

- **Commands:** (automatic)
- **How to use:** Runs when plugins load. To restore, close the app and copy a backup over data.json. Notes are not included.
- **Data / needs:** backups/

## utils/git_sync
Version history.

- **Commands:** Git: save version
- **How to use:** Run after a study session. Add a private remote to upload.
- **Data / needs:** Needs git with user.name and user.email set

## utils/units
Unit converter and constants.

- **Commands:** Units: convert; Units: physics constants
- **How to use:** Type e.g. 10 km mi. Length: km m cm mi ft in. Mass: kg g lb.
- **Data / needs:** Nothing saved
