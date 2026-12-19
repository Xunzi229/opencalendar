use chrono::{Datelike, NaiveDate};
use tauri::image::Image;

const DATES: [&[u8]; 31] = [
  include_bytes!("../icons/dates/1.png"),
  include_bytes!("../icons/dates/2.png"),
  include_bytes!("../icons/dates/3.png"),
  include_bytes!("../icons/dates/4.png"),
  include_bytes!("../icons/dates/5.png"),
  include_bytes!("../icons/dates/6.png"),
  include_bytes!("../icons/dates/7.png"),
  include_bytes!("../icons/dates/8.png"),
  include_bytes!("../icons/dates/9.png"),
  include_bytes!("../icons/dates/10.png"),
  include_bytes!("../icons/dates/11.png"),
  include_bytes!("../icons/dates/12.png"),
  include_bytes!("../icons/dates/13.png"),
  include_bytes!("../icons/dates/14.png"),
  include_bytes!("../icons/dates/15.png"),
  include_bytes!("../icons/dates/16.png"),
  include_bytes!("../icons/dates/17.png"),
  include_bytes!("../icons/dates/18.png"),
  include_bytes!("../icons/dates/19.png"),
  include_bytes!("../icons/dates/20.png"),
  include_bytes!("../icons/dates/21.png"),
  include_bytes!("../icons/dates/22.png"),
  include_bytes!("../icons/dates/23.png"),
  include_bytes!("../icons/dates/24.png"),
  include_bytes!("../icons/dates/25.png"),
  include_bytes!("../icons/dates/26.png"),
  include_bytes!("../icons/dates/27.png"),
  include_bytes!("../icons/dates/28.png"),
  include_bytes!("../icons/dates/29.png"),
  include_bytes!("../icons/dates/30.png"),
  include_bytes!("../icons/dates/31.png"),
];

pub fn for_day(day: u32) -> tauri::Result<Image<'static>> {
  Image::from_bytes(DATES[(day.clamp(1, 31) - 1) as usize])
}

pub fn for_changed_date(
  current: &mut NaiveDate,
  today: NaiveDate,
) -> tauri::Result<Option<Image<'static>>> {
  if *current == today {
    return Ok(None);
  }
  let icon = for_day(today.day())?;
  *current = today;
  Ok(Some(icon))
}

#[cfg(test)]
mod tests {
  use super::{for_changed_date, for_day, Datelike, NaiveDate};
  use std::{hint::black_box, time::Instant};

  #[test]
  fn every_date_decodes_to_a_high_resolution_tray_icon() {
    for day in 1..=31 {
      let icon = for_day(day).unwrap();
      assert_eq!((icon.width(), icon.height()), (64, 64));
    }
  }

  #[test]
  fn refreshes_once_per_full_date_even_when_the_day_number_matches() {
    let mut current = NaiveDate::from_ymd_opt(2026, 11, 1).unwrap();
    for today in [
      NaiveDate::from_ymd_opt(2026, 12, 1).unwrap(),
      NaiveDate::from_ymd_opt(2026, 12, 31).unwrap(),
      NaiveDate::from_ymd_opt(2027, 1, 1).unwrap(),
    ] {
      assert!(for_changed_date(&mut current, today).unwrap().is_some());
      assert_eq!(current, today);
      assert!(for_changed_date(&mut current, today).unwrap().is_none());
    }
  }

  #[test]
  fn skips_decoding_on_twenty_same_day_reopens() {
    let today = NaiveDate::from_ymd_opt(2026, 12, 19).unwrap();
    let mut current = today;
    let mut decode = [0; 20];
    let mut check = [0; 20];
    let mut skipped = 0;
    for i in 0..20 {
      let start = Instant::now();
      let icon = for_day(black_box(today.day())).unwrap();
      decode[i] = start.elapsed().as_nanos();
      assert_eq!(icon.width(), 64);

      let start = Instant::now();
      let result = for_changed_date(&mut current, black_box(today)).unwrap();
      check[i] = start.elapsed().as_nanos();
      if result.is_none() {
        skipped += 1;
      }
    }
    assert_eq!(skipped, 20);
    decode.sort_unstable();
    check.sort_unstable();
    println!(
      "PERF tray_icon n=20 decode_ns p50={} p95={} same_day_ns p50={} p95={} skipped={skipped}",
      decode[9], decode[18], check[9], check[18]
    );
  }
}
