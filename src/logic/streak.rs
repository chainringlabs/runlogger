use crate::models::analytics::{Analytics, DailyData, MonthlyData, YEAR_GOAL_DAYS};
use crate::models::run::Run;
use jiff::{civil::Date, ToSpan};
use std::collections::BTreeMap;

pub const DAILY_GOAL_MILES: f64 = 1.0;
/// A Monday–Sunday week qualifies with runs on at least this many dates.
pub const WEEKLY_GOAL_DAYS: u32 = 3;
const WEEK_DAYS: i64 = 7;
const MONTHS_TO_SHOW: usize = 12;
const TREND_DAYS: i64 = 14;

/// Computes every analytics figure as of `today`. Runs dated after today are
/// ignored, so all figures describe the same history.
// @spec AN-002, AN-003, AN-004, AN-005, AN-006, AN-007, AN-015, AN-018, AN-019
pub fn calculate_analytics(runs: &[Run], today: Date) -> Analytics {
    let runs: Vec<&Run> = runs.iter().filter(|r| r.date <= today).collect();
    if runs.is_empty() {
        return Analytics::empty();
    }

    let daily_totals = group_by_date(&runs);
    let today_goal_met = daily_totals.get(&today).is_some_and(|&d| goal_met(d));
    let weekly_run_days = group_by_week(&daily_totals);
    let this_week = week_start(today);
    let week_run_days = weekly_run_days.get(&this_week).copied().unwrap_or(0);
    let (total_runs, average_distance) = window_stats(&runs, Date::MIN);
    let total_distance = runs.iter().map(|r| r.distance_miles).sum();

    let year_start = today.first_of_year();
    let (runs_this_week, average_distance_this_week) = window_stats(&runs, days_back(today, 6));
    let (runs_this_month, average_distance_this_month) = window_stats(&runs, days_back(today, 29));
    let (runs_this_year, average_distance_this_year) = window_stats(&runs, year_start);

    let goal_days_this_year = daily_totals
        .range(year_start..)
        .filter(|(_, &miles)| goal_met(miles))
        .count() as i32;

    Analytics {
        current_streak: calculate_current_streak(&daily_totals, today, today_goal_met),
        longest_streak: calculate_longest_streak(&daily_totals),
        total_runs,
        total_distance,
        average_distance,
        runs_this_week,
        runs_this_month,
        runs_this_year,
        recent_trend: calculate_recent_trend(&daily_totals, today),
        days_remaining_to_year_goal: YEAR_GOAL_DAYS - goal_days_this_year,
        year_goal_completion_percentage: goal_days_this_year as f64 / YEAR_GOAL_DAYS as f64 * 100.0,
        average_distance_this_week,
        average_distance_this_month,
        average_distance_this_year,
        monthly_breakdown: calculate_monthly_breakdown(&runs, MONTHS_TO_SHOW),
        today_goal_met,
        current_weekly_streak: calculate_current_weekly_streak(
            &weekly_run_days,
            this_week,
            week_qualifies(week_run_days),
        ),
        longest_weekly_streak: calculate_longest_weekly_streak(&weekly_run_days),
        week_run_days,
    }
}

/// A distance in whole hundredths of a mile — the precision the screen shows.
pub fn hundredths(miles: f64) -> i64 {
    (miles * 100.0).round() as i64
}

/// A distance as shown on screen: two decimals from the same hundredths
/// `goal_met` uses, so the display and the goal status always agree.
pub fn format_miles(miles: f64) -> String {
    let h = hundredths(miles);
    format!("{}.{:02} mi", h / 100, h % 100)
}

/// Whether a day's total meets the daily goal, judged at displayed precision.
// @spec AN-001
pub fn goal_met(total_miles: f64) -> bool {
    hundredths(total_miles) >= hundredths(DAILY_GOAL_MILES)
}

/// Whether a Monday–Sunday week with runs on `run_days` distinct dates qualifies.
// @spec AN-017
pub fn week_qualifies(run_days: u32) -> bool {
    run_days >= WEEKLY_GOAL_DAYS
}

fn days_back(today: Date, days: i64) -> Date {
    today.checked_sub(days.days()).unwrap_or(Date::MIN)
}

/// Run count and average distance per run for runs dated on or after `start`.
fn window_stats(runs: &[&Run], start: Date) -> (u32, f64) {
    let in_window: Vec<f64> = runs
        .iter()
        .filter(|r| r.date >= start)
        .map(|r| r.distance_miles)
        .collect();
    let count = in_window.len() as u32;
    let average = if count > 0 {
        in_window.iter().sum::<f64>() / count as f64
    } else {
        0.0
    };
    (count, average)
}

fn group_by_date(runs: &[&Run]) -> BTreeMap<Date, f64> {
    let mut daily_totals: BTreeMap<Date, f64> = BTreeMap::new();

    for run in runs {
        *daily_totals.entry(run.date).or_insert(0.0) += run.distance_miles;
    }

    daily_totals
}

/// The Monday that starts the Monday–Sunday week containing `date`.
fn week_start(date: Date) -> Date {
    days_back(date, i64::from(date.weekday().to_monday_zero_offset()))
}

/// Distinct run dates per week, keyed by each week's Monday.
fn group_by_week(daily_totals: &BTreeMap<Date, f64>) -> BTreeMap<Date, u32> {
    let mut weeks: BTreeMap<Date, u32> = BTreeMap::new();
    for &date in daily_totals.keys() {
        *weeks.entry(week_start(date)).or_insert(0) += 1;
    }
    weeks
}

/// Counts back from today when today is goal-met, otherwise from yesterday:
/// an unfinished today can extend the streak but never breaks it.
fn calculate_current_streak(
    daily_totals: &BTreeMap<Date, f64>,
    today: Date,
    today_goal_met: bool,
) -> u32 {
    let start = if today_goal_met {
        Some(today)
    } else {
        today.yesterday().ok()
    };
    count_back(start, 1, |date| {
        daily_totals.get(&date).is_some_and(|&m| goal_met(m))
    })
}

/// Counts back from this week when it qualifies, otherwise from last week:
/// an unfinished week can extend the weekly streak but never breaks it.
fn calculate_current_weekly_streak(
    weekly_run_days: &BTreeMap<Date, u32>,
    this_week: Date,
    this_week_qualifies: bool,
) -> u32 {
    let start = if this_week_qualifies {
        Some(this_week)
    } else {
        this_week.checked_sub(WEEK_DAYS.days()).ok()
    };
    count_back(start, WEEK_DAYS, |monday| {
        weekly_run_days
            .get(&monday)
            .is_some_and(|&d| week_qualifies(d))
    })
}

fn calculate_longest_streak(daily_totals: &BTreeMap<Date, f64>) -> u32 {
    longest_consecutive(
        daily_totals
            .iter()
            .filter(|(_, &m)| goal_met(m))
            .map(|(&d, _)| d),
        1,
    )
}

fn calculate_longest_weekly_streak(weekly_run_days: &BTreeMap<Date, u32>) -> u32 {
    longest_consecutive(
        weekly_run_days
            .iter()
            .filter(|(_, &d)| week_qualifies(d))
            .map(|(&m, _)| m),
        WEEK_DAYS,
    )
}

/// Consecutive qualifying periods, `step` days apart, counted back from `start`.
fn count_back(start: Option<Date>, step: i64, qualifies: impl Fn(Date) -> bool) -> u32 {
    let mut streak = 0;
    let mut current = start;
    while let Some(date) = current.filter(|&d| qualifies(d)) {
        streak += 1;
        current = date.checked_sub(step.days()).ok();
    }
    streak
}

/// The longest run of `dates` (oldest first) that are each `step` days apart.
fn longest_consecutive(dates: impl Iterator<Item = Date>, step: i64) -> u32 {
    let mut longest = 0;
    let mut current = 0;
    let mut prev: Option<Date> = None;
    for date in dates {
        let continues = prev.is_some_and(|p| p.checked_add(step.days()).ok() == Some(date));
        current = if continues { current + 1 } else { 1 };
        longest = longest.max(current);
        prev = Some(date);
    }
    longest
}

fn calculate_recent_trend(daily_totals: &BTreeMap<Date, f64>, today: Date) -> Vec<DailyData> {
    (0..TREND_DAYS)
        .rev()
        .map(|back| {
            let date = days_back(today, back);
            DailyData {
                date,
                distance: daily_totals.get(&date).copied().unwrap_or(0.0),
            }
        })
        .collect()
}

fn calculate_monthly_breakdown(runs: &[&Run], months: usize) -> Vec<MonthlyData> {
    // Group runs by (year, month)
    let mut monthly_totals: BTreeMap<(i32, u32), (f64, u32)> = BTreeMap::new();

    for run in runs {
        let key = (
            i32::from(run.date.year()),
            u32::from(run.date.month().unsigned_abs()),
        );
        let entry = monthly_totals.entry(key).or_insert((0.0, 0));
        entry.0 += run.distance_miles;
        entry.1 += 1;
    }

    // Newest month first, limited to `months`
    monthly_totals
        .into_iter()
        .rev()
        .take(months)
        .map(|((year, month), (total_distance, run_count))| MonthlyData {
            year,
            month,
            total_distance,
            run_count,
            average_distance: total_distance / run_count as f64,
        })
        .collect()
}

#[cfg(test)]
mod tests;
