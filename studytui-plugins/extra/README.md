# extra plugins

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
