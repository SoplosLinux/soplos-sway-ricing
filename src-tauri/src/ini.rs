// Reading and changing single keys of an `key=value` file (Fuzzel, Mako) without touching the
// rest of it. Section "" is what comes before the first `[section]`.

fn header(line: &str) -> Option<&str> {
    let t = line.trim();
    t.strip_prefix('[').and_then(|r| r.strip_suffix(']'))
}

fn pair(line: &str) -> Option<(&str, &str)> {
    let t = line.trim();
    if t.starts_with('#') || t.starts_with(';') || t.starts_with('[') { return None; }
    let (k, v) = t.split_once('=')?;
    Some((k.trim(), v.trim()))
}

pub fn get(text: &str, section: &str, key: &str) -> Option<String> {
    let mut cur = "";
    for line in text.lines() {
        if let Some(h) = header(line) { cur = h; continue; }
        if cur == section {
            if let Some((k, v)) = pair(line) { if k == key { return Some(v.to_string()); } }
        }
    }
    None
}

pub fn set(text: &str, section: &str, key: &str, value: &str) -> String {
    if get(text, section, key).as_deref() == Some(value) { return text.to_string(); }
    let mut lines: Vec<String> = text.lines().map(|l| l.to_string()).collect();
    let mut cur = String::new();
    let mut found = None;
    let mut end_of_section: Option<usize> = if section.is_empty() { Some(0) } else { None };
    for (i, line) in lines.iter().enumerate() {
        if let Some(h) = header(line) {
            cur = h.to_string();
            if cur == section && end_of_section.is_none() { end_of_section = Some(i + 1); }
            continue;
        }
        if cur == section {
            if let Some((k, _)) = pair(line) {
                if k == key && found.is_none() { found = Some(i); }
                end_of_section = Some(i + 1);
            }
        }
    }
    match (found, end_of_section) {
        (Some(i), _) => lines[i] = format!("{key}={value}"),
        (None, Some(at)) => lines.insert(at, format!("{key}={value}")),
        (None, None) => {
            if lines.last().map_or(false, |l| !l.trim().is_empty()) { lines.push(String::new()); }
            lines.push(format!("[{section}]"));
            lines.push(format!("{key}={value}"));
        }
    }
    let mut r = lines.join("\n");
    r.push('\n');
    r
}

#[cfg(test)]
mod tests {
    use super::*;
    const T: &str = "# c\nfont=A\nwidth=40\n\n[main]\nanchor=center\n\n[border]\nradius=50\n";
    #[test] fn gets_by_section() {
        assert_eq!(get(T, "", "width").as_deref(), Some("40"));
        assert_eq!(get(T, "main", "anchor").as_deref(), Some("center"));
        assert_eq!(get(T, "border", "width"), None);
    }
    #[test] fn same_value_is_identical() { assert_eq!(set(T, "main", "anchor", "center"), T); }
    #[test] fn replaces_and_keeps_the_rest() {
        let r = set(T, "border", "radius", "10");
        assert!(r.contains("radius=10\n") && r.contains("# c\n") && r.contains("[main]\nanchor=center\n"));
    }
    #[test] fn adds_in_its_section() {
        let r = set(T, "main", "lines", "12");
        assert_eq!(get(&r, "main", "lines").as_deref(), Some("12"));
        assert_eq!(get(&r, "border", "radius").as_deref(), Some("50"));
    }
    #[test] fn adds_before_the_first_section_when_sectionless() {
        let r = set(T, "", "margin", "9");
        assert!(r.find("margin=9").unwrap() < r.find("[main]").unwrap());
    }
    #[test] fn adds_a_missing_section() {
        assert!(set(T, "colors", "text", "fff").ends_with("[colors]\ntext=fff\n"));
    }
}
