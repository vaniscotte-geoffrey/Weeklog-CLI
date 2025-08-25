use chrono::{Datelike, Local, NaiveDate, Weekday};
use crate::model::Task;

pub fn resolve_date_from_options(date: Option<String>, day: Option<String>) -> Option<NaiveDate> {
    if date.is_some() && day.is_some() {
        return None;
    }
    if let Some(d) = date {
        return NaiveDate::parse_from_str(&d, "%d/%m/%Y").ok();
    }
    if let Some(day_str) = day {
        let target_day = match day_str.to_lowercase().as_str() {
            "monday" => Weekday::Mon,
            "tuesday" => Weekday::Tue,
            "wednesday" => Weekday::Wed,
            "thursday" => Weekday::Thu,
            "friday" => Weekday::Fri,
            "saturday" => Weekday::Sat,
            "sunday" => Weekday::Sun,

            "lundi" => Weekday::Mon,
            "mardi" => Weekday::Tue,
            "mercredi" => Weekday::Wed,
            "jeudi" => Weekday::Thu,
            "vendredi" => Weekday::Fri,
            "samedi" => Weekday::Sat,
            "dimanche" => Weekday::Sun,
            _ => return None,
        };
        let today = Local::now().date_naive();
        let today_weekday = today.weekday();
        let diff = (target_day.num_days_from_monday() as i32 - today_weekday.num_days_from_monday() as i32).rem_euclid(7);
        return Some(today + chrono::Duration::days(diff as i64));
    }

    Some(Local::now().date_naive())
}

pub fn get_week_dates(date: NaiveDate) -> Vec<NaiveDate> {
    let weekday = date.weekday().num_days_from_monday();
    let monday = date - chrono::Duration::days(weekday as i64);
    (0..7).map(|i| monday + chrono::Duration::days(i)).collect()
}

pub fn generate_report(tasks: Vec<Task>) {
    let mut grouped: std::collections::BTreeMap<NaiveDate, Vec<Task>> = std::collections::BTreeMap::new();
    for task in tasks {
        grouped.entry(task.date).or_default().push(task);
    }

    println!("\n--- Rapport Hebdomadaire ---\n");

    for (date, day_tasks) in grouped {
        let day_name = get_french_day_name(date.weekday());
        println!("{} {}:", day_name, date.format("%d/%m"));

        for task in day_tasks {
            println!("    [{:.1}h] {} - {}", task.time, task.project, task.description);
        }

        println!();
    }
}

fn get_french_day_name(day: chrono::Weekday) -> &'static str {
    match day {
        chrono::Weekday::Mon => "Lundi",
        chrono::Weekday::Tue => "Mardi",
        chrono::Weekday::Wed => "Mercredi",
        chrono::Weekday::Thu => "Jeudi",
        chrono::Weekday::Fri => "Vendredi",
        chrono::Weekday::Sat => "Samedi",
        chrono::Weekday::Sun => "Dimanche",
    }
}

