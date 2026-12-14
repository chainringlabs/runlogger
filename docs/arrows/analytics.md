# Arrow: analytics

The daily-goal measures (current/longest streak, year goal), the weekly streaks (current/longest), volume statistics, and the Analytics screen.

## Status

**AUDITED** — audited 2026-10-12 (git SHA `88de5b9`); since then display rounding, month colors, period labels (AN-010), recompute-past-midnight (AN-008) and the weekly streaks (AN-017–AN-021) landed with tests. All 21 specs implemented and tested.

## References

### HLD
- docs/high-level-design.md

### LLD
- docs/intent/analytics/analytics-design.md

### EARS
- docs/intent/analytics/analytics-specs.md (21 specs)

### Tests
- src/input/tests/errors.rs (AN-014)
- src/input/tests/refresh.rs (AN-008)
- src/logic/streak/tests/mod.rs (AN-001, AN-002, AN-003, AN-004, AN-005, AN-006, AN-007, AN-011, AN-013, AN-015)
- src/logic/streak/tests/weekly.rs (AN-013, AN-015, AN-017, AN-018, AN-019)
- src/ui/screens/analytics/tests/history.rs (AN-001, AN-011, AN-012)
- src/ui/screens/analytics/tests/mod.rs (AN-011, AN-012, AN-013, AN-014)
- src/ui/screens/analytics/tests/stats.rs (AN-010)
- src/ui/screens/analytics/tests/streaks.rs (AN-009, AN-013, AN-016, AN-020, AN-021)

### Code
- src/input/mod.rs (AN-008, AN-014)
- src/logic/streak.rs (AN-001, AN-002, AN-003, AN-004, AN-005, AN-006, AN-007, AN-015, AN-017, AN-018, AN-019)
- src/models/analytics.rs (AN-013)
- src/ui/screens/analytics/history.rs (AN-011, AN-012, AN-013)
- src/ui/screens/analytics/mod.rs (AN-011, AN-012, AN-014)
- src/ui/screens/analytics/stats.rs (AN-010)
- src/ui/screens/analytics/streaks.rs (AN-009, AN-016, AN-020, AN-021)

## Architecture

**Purpose:** Show whether the user is meeting the 1-mile-per-day goal and how much they have run.

**Key Components:**
1. `calculate_analytics(runs, today)` — pure function: drops runs after today, then computes every figure
2. `goal_met` / `week_qualifies` — the daily-goal rule at displayed (hundredths) precision, used by every streak, year-goal and chart-color decision; the weekly rule (3 run days in a Monday–Sunday week); daily and weekly streaks share `count_back` and `longest_consecutive`
3. `models/analytics.rs` — `Analytics` (including `today_goal_met` and the weekly streak fields), `DailyData`, `MonthlyData`, `Analytics::empty()`
4. `screens/analytics/` — layout and error panel (`mod.rs`), Streaks with the run-today and this-week hints, statistics, and the 14-day chart beside the 46-column monthly panel (`history.rs`)

## Spec Coverage

| Category | Spec IDs | Implemented | Deferred | Gaps | Tested |
|----------|----------|-------------|----------|------|--------|
| Daily Goal | AN-001, AN-002, AN-003, AN-004 | 4 | 0 | 0 | 4 |
| Weekly Rule | AN-017, AN-018, AN-019 | 3 | 0 | 0 | 3 |
| Statistics | AN-005, AN-006, AN-007, AN-015 | 4 | 0 | 0 | 4 |
| Screen | AN-008, AN-009, AN-016, AN-020, AN-021, AN-010, AN-011, AN-012, AN-013, AN-014 | 10 | 0 | 0 | 10 |

**Summary:** 21 of 21 specs marked implemented; 21 of 21 cited by a test. Untested: none.

## Key Findings

1. **Tiny panels** — when the chart panel is under 5 rows tall, no day lines show, not even today. With the 7-row Streaks panel this applies to terminals shorter than about 28 rows, including the common 80×24.

## Work Required

### Nice to Have
1. Drop the chart's header lines before today's line on very short terminals.
