# Endurance protocol

At 25 Hz each profile runs 90,000, 360,000 and 720,000 virtual ticks. One Session object is reused within each row with 180, 720 and 1,440 replacement sessions respectively. Each work item gets 64 quarter-second reducer steps and a repeated emergency stop. Timeline and observation ceilings are 48 and eight, retries at most one. The queue is replaced between windows. This models repeated sessions over one, four and eight hours. It intentionally respects per-session expiry. It cannot show long-lived process stability, allocator fragmentation or device leaks across real hours.

The [wall test](STRESS_TEST_RESULTS.md) uses Python process CPU time divided by monotonic elapsed time. RSS is sampled at entry, frame production and exit after ledger closure. Peaks are sampled lower bounds. Interpreter reuse and allocator caching affect comparisons. Actual wall soak on CI targets 12 seconds total. For a longer isolated run use --seconds 600 and monitor OS handles independently. Neither mode continuously runs the installed UI. Record full process tree counters on December 28 before considering longer trials.

Fail on incorrect final state, retained pending actions, budget or queue violations, failed worker joins, leaked preview after cancellation or timeout. Flag sustained upward RSS across equal intervals for investigation. A brief flat sample cannot rule out leaks.
