# Disposable virtual workspace

Each objective owns a new Workspace. It contains an editor with title and body, a four-column eight-row sheet, a synthetic Documents directory with sample.txt and agenda.txt, Reports navigation, focus, selection, position, scroll offset, open windows and a possible blocking notice. The active workbook shows Name, Task, Date and Status in A1:D1. An explicit open task starts with that window closed.

Write replaces the body. Edit addresses paragraph 1 or 2. Read snapshots both paragraphs. Select and click store the named title or body target. Scroll sets a bounded virtual offset. Sheet range and format are distinct operations. Set stores literal text without evaluating it. Rename changes an in-memory label in Documents. “This file” designates sample.txt. These operations accept neither paths nor scripts. The UI displays state and a list of verified effects. Emergency discards the virtual content.

The revision increases on mutations and invalidations. Full snapshot equality protects against out-of-band state changes even without a revision bump. The test harness can move a window, change focus, inject a dialog or corrupt a resulting value. No desktop window, account or physical device is opened. There is no persistent filesystem, spreadsheet engine, OS event injection or cross-task editing history.
