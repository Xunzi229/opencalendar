use chrono::NaiveDate;
use std::sync::LazyLock;

static MONTHS: LazyLock<Vec<(NaiveDate, &'static str)>> = LazyLock::new(|| {
    include_str!("../../resources/lunar-months.txt")
        .lines()
        .map(|line| {
            let (start, name) = line.split_once(' ').unwrap();
            (start.parse().unwrap(), name)
        })
        .collect()
});

const DAYS: [&str; 30] = [
    "初一", "初二", "初三", "初四", "初五", "初六", "初七", "初八", "初九", "初十", "十一", "十二",
    "十三", "十四", "十五", "十六", "十七", "十八", "十九", "二十", "廿一", "廿二", "廿三", "廿四",
    "廿五", "廿六", "廿七", "廿八", "廿九", "三十",
];

pub fn labels(date: NaiveDate) -> (String, &'static str) {
    let index = MONTHS.partition_point(|(start, _)| *start <= date);
    let (start, month) = MONTHS[index - 1];
    let day = DAYS[(date - start).num_days() as usize];
    (
        format!("{month}{day}"),
        if start == date { month } else { day },
    )
}
