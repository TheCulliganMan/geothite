//! Fixed local calendar for fresh, unsaved native map starts.

use anyhow::{Result, bail};
use crystal_core::systems::time::GameDate;

pub(super) fn parse_render_date(input: &str) -> Result<GameDate> {
    let fields = input.split('-').collect::<Vec<_>>();
    if fields.len() != 3 || fields[0].len() != 4 || fields[1].len() != 2 || fields[2].len() != 2 {
        bail!("--date must be YYYY-MM-DD");
    }
    let year = fields[0].parse::<i32>()?;
    let month = fields[1].parse::<u8>()?;
    let day = fields[2].parse::<u8>()?;
    let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
    let max = match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if leap => 29,
        2 => 28,
        _ => 0,
    };
    if !(2000..=2099).contains(&year) || day == 0 || day > max {
        bail!("--date must be a real Gregorian date in 2000..2099");
    }
    Ok(GameDate::new(year, month, day))
}

pub(super) fn ensure_render_hour(hour: u8) -> Result<()> {
    if hour >= 24 {
        bail!("--hour must be in 0..24");
    }
    Ok(())
}
