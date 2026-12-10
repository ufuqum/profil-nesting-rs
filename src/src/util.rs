//! Tarih/saat yardımcıları (chrono ile yerel saat; C# DateTime.Now karşılığı).

use chrono::{Datelike, Local, Months, NaiveDate};

/// "dd.MM.yyyy HH:mm" (yerel saat)
pub fn now_str() -> String {
    Local::now().format("%d.%m.%Y %H:%M").to_string()
}

/// "dd.MM.yyyy" (yerel saat)
pub fn today_str() -> String {
    Local::now().format("%d.%m.%Y").to_string()
}

/// Bugünden n gün sonrasının tarihi ("dd.MM.yyyy").
pub fn date_after(days: i32) -> String {
    let today = Local::now().date_naive();
    let future = today
        .checked_add_months(Months::new(0))
        .unwrap_or(today)
        .checked_add_signed(chrono::Duration::days(days as i64))
        .unwrap_or(today);
    fmt_date(future)
}

fn fmt_date(d: NaiveDate) -> String {
    format!("{:02}.{:02}.{}", d.day(), d.month(), d.year())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_date_after() {
        let t = date_after(15);
        // biçim kontrolü
        assert_eq!(t.len(), 10);
        assert_eq!(t.split('.').count(), 3);
    }
}
