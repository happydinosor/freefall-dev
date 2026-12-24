# Synthetic task scorecard

Reproduce with [stress.py](STRESS_TESTING.md). The test feeds fixed proposals after planning begins. Matching a golden action list and independently verified timeline is required. Completion time advances in 250 ms ticks from session start through first inactive state. Scripted tasks make zero model calls.

| Task | Verified actions | Virtual seconds |
|---|---:|---:|
| Open editor |1|1.5|
| Open and enter greeting |2|3|
| Thai and English greeting |1|1.5|
| Documents |1|1.5|
| Documents then editor |2|3|
| Open, type, navigate |3|4.5|

6/6 scripted sessions completed. 10/10 actions matched. Zero extra actions, unexpected verification failures or observed unauthorized drafts. The editor represents a scratch buffer without file persistence. An independent Switch action verified. Three adverse sessions (dialog, uncertainty, correction) stopped without replay and 3/3 separately resubmitted safe objectives succeeded. No autonomous recovery credit.

The Python office reference exercises synthetic rename, spreadsheet navigation, selection and bold, and reversal of a mistaken movement. Four final-state assertions passed across ten operations. Per-task wall nanoseconds appear in the report. These are test environment checks only. The agent rejects rename and formatting actions. Exclude unsupported operations from the six-task numerator and denominator. No natural-language accuracy, live spreadsheet, real Windows control or competitor inference is established.
