// 原生实验版没有独立的安装包，检查版本时只链接到公开发布页。
pub const RELEASES: &str = "https://github.com/Xunzi229/opencalendar/releases";

pub fn newer_release(current: &str, tag: &str) -> Option<String> {
    let latest = version(tag.strip_prefix('v')?)?;
    let (base, preview) = current
        .split_once('-')
        .map_or((current, false), |(base, _)| (base, true));
    let installed = version(base)?;
    (latest > installed || (latest == installed && preview))
        .then(|| format!("{RELEASES}/tag/{tag}"))
}

fn version(text: &str) -> Option<[u32; 3]> {
    let mut parts = text.split('.');
    let mut values = [0; 3];
    for n in &mut values {
        let part = parts.next()?;
        if !part.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        *n = part.parse().ok()?;
    }
    parts.next().is_none().then_some(values)
}
