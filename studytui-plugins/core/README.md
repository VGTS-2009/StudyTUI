# core plugins

## core/media_sync
Pictures, PDFs, formulae and Google Drive sync.

- **Commands:** Attach picture; Attach PDF; Open attachment; Add formula (LaTeX); Drive: push (upload); Drive: pull (download)
- **How to use:** Select a note in Notes, open Plugins and run a command. For attachments, paste the file path. For formulae type LaTeX such as E = mc^2. Pull before studying and push afterwards.
- **Data / needs:** files/ . Sync needs rclone with a remote named gdrive

## core/revision
Creates review tasks 1, 3, 7 and 14 days ahead.

- **Commands:** Plan spaced revision
- **How to use:** Run it and type the topic. Tick the tasks off as you revise.
- **Data / needs:** Tasks

## core/flashcards
Quiz from a note.

- **Commands:** Flashcard quiz (selected note)
- **How to use:** Write one card per line as question :: answer, select the note, run the quiz and type any answer to see the correct one.
- **Data / needs:** Nothing saved

## core/focus
Logs focus sessions.

- **Commands:** Focus: start; Focus: stop
- **How to use:** Start before studying and stop after. Today's total shows on Home.
- **Data / needs:** focus.txt

## core/countdown
Open task count on Home.

- **Commands:** Add revision task for tomorrow
- **How to use:** The count appears by itself. The command adds one task due tomorrow.
- **Data / needs:** Tasks
