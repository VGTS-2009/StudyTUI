# Plugin guide

Open the **Plugins** tab (or press `:`). Click a plugin name to turn it on or off, and a command to run it. Data paths are inside `.studytui` in your home folder.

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

## extra/exam_planner
Spreads topics over the days before an exam.

- **Commands:** Exam planner: split syllabus
- **How to use:** Add a future exam first, pick its number, then list topics separated by commas.
- **Data / needs:** Tasks

## extra/attendance
Class attendance with a 75% warning.

- **Commands:** Attendance: mark; Attendance: summary
- **How to use:** Mark with the subject then p (present) or a (absent), e.g. Physics p. Change MIN in the file for another limit.
- **Data / needs:** files/attendance.txt

## extra/grades
GPA and final exam marks.

- **Commands:** Grades: GPA; Grades: marks needed in final
- **How to use:** GPA: enter credits:points pairs, e.g. 4:9, 3:8. Final: current, final weight, target, e.g. 70 40 80.
- **Data / needs:** Nothing saved

## extra/timetable
Weekly classes, today's on Home.

- **Commands:** Timetable: add class; Timetable: show week; Timetable: remove class
- **How to use:** Add as Mon 09:00 Physics. Remove by its number.
- **Data / needs:** files/timetable.txt

## extra/citations
Simple BibTeX reference list.

- **Commands:** Citations: add; Citations: list
- **How to use:** Enter key, authors, title, year with | between them.
- **Data / needs:** files/references.bib

## extra/calendar_export
Exports open dated items.

- **Commands:** Calendar: export .ics
- **How to use:** Run it, then import the file into your calendar app. Export again after changes.
- **Data / needs:** calendar.ics

## extra/weekly_report
Focus time and tasks by subject.

- **Commands:** Weekly report
- **How to use:** Focus minutes cover 7 days. Task completion covers all time.
- **Data / needs:** Nothing saved

## study/leitner
Flashcards in five boxes.

- **Commands:** Leitner: review selected note
- **How to use:** Cards are question :: answer lines. Press Enter to reveal, answer y or n. Correct cards return after 2, 4, 8 or 16 days, wrong ones after 1. Keep cards short.
- **Data / needs:** files/leitner.txt

## study/mistake_log
Record and review mistakes.

- **Commands:** Mistakes: add; Mistakes: review
- **How to use:** Enter subject, question and the reason.
- **Data / needs:** files/mistakes.txt

## study/feynman
Explain a topic to find gaps.

- **Commands:** Feynman check
- **How to use:** Name the topic, explain it simply, then list gaps. A gap becomes a task.
- **Data / needs:** files/feynman.txt

## study/past_papers
Past paper scores.

- **Commands:** Past paper: add; Past paper: progress
- **How to use:** Enter subject, score, maximum, minutes, e.g. Physics 62 80 150.
- **Data / needs:** files/papers.txt

## planning/daily_planner
Three most urgent items.

- **Commands:** Daily planner: top 3
- **How to use:** Run it each morning.
- **Data / needs:** Nothing saved

## planning/syllabus
Chapter checklist with percentages.

- **Commands:** Syllabus: add chapter; Syllabus: tick / progress
- **How to use:** Add as Physics: Optics. Enter a number to tick or untick it.
- **Data / needs:** files/syllabus.txt

## planning/exam_banner
Next exam countdown on Home.

- **Commands:** (automatic)
- **How to use:** Add an exam with a date.
- **Data / needs:** Nothing saved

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
