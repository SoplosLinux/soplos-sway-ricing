// The page "Workspaces": how many there are. Each one has two lines in the file of Sway:
//   bindsym $mod+N workspace number K            go to it
//   bindsym $mod+Shift+N move container to workspace number K
// 1..9 use the keys 1..9, 10 uses 0; 11..20 use the same keys with Ctrl. Only those lines are
// added or removed.

use crate::shortcuts_files::{bind_lines, Bind};

pub const MAX: u32 = 20;

fn key(k: u32) -> String {
    let (ctrl, n) = if k > 10 { (true, k - 10) } else { (false, k) };
    let digit = if n == 10 { 0 } else { n };
    format!("{}{digit}", if ctrl { "$mod+Ctrl+" } else { "$mod+" })
}

fn go(k: u32) -> String { format!("bindsym {} workspace number {k}", key(k)) }
fn carry(k: u32) -> String {
    // 1..10: $mod+Shift+N. 11..20: $mod+Shift+Ctrl+N.
    let keys = if k > 10 { key(k).replacen("$mod+Ctrl+", "$mod+Shift+Ctrl+", 1) } else { key(k).replacen("$mod+", "$mod+Shift+", 1) };
    format!("bindsym {keys} move container to workspace number {k}")
}

fn number_of(b: &Bind) -> Option<(bool, u32)> {
    if let Some(n) = b.command.strip_prefix("workspace number ") { return n.trim().parse().ok().map(|k| (false, k)); }
    if let Some(n) = b.command.strip_prefix("move container to workspace number ") { return n.trim().parse().ok().map(|k| (true, k)); }
    None
}

/// The highest workspace that has its key.
pub fn count(text: &str) -> u32 {
    bind_lines(text).iter().filter_map(|b| number_of(b).filter(|(c, _)| !c).map(|(_, k)| k)).max().unwrap_or(0)
}

pub fn set_count(text: &str, n: u32) -> Result<String, String> {
    if n == 0 || n > MAX { return Err(format!("1..{MAX} workspaces")); }
    let binds = bind_lines(text);
    let mut drop: Vec<usize> = Vec::new();
    let mut have_go = std::collections::HashSet::new();
    let mut have_carry = std::collections::HashSet::new();
    let mut last = None;
    for b in &binds {
        if let Some((c, k)) = number_of(b) {
            last = Some(b.line);
            if k > n { drop.push(b.line); } else if c { have_carry.insert(k); } else { have_go.insert(k); }
        }
    }
    let mut lines: Vec<String> = text.lines().map(|l| l.to_string()).collect();
    let mut add: Vec<String> = Vec::new();
    for k in 1..=n {
        if !have_go.contains(&k) { add.push(go(k)); }
        if !have_carry.contains(&k) { add.push(carry(k)); }
    }
    // Insert after the last workspace line that stays, else after the last one that was there, else at the end.
    let at = binds.iter().filter_map(|b| number_of(b).filter(|_| !drop.contains(&b.line)).map(|_| b.line)).max().or(last).map(|i| i + 1).unwrap_or(lines.len());
    for (j, l) in add.into_iter().enumerate() { lines.insert(at + j, l); }
    // Removing after inserting would move the numbers: the lines to drop are before `at` or
    // after it; compute their new positions.
    let inserted = lines.len() - text.lines().count();
    let mut idx: Vec<usize> = drop.iter().map(|&i| if i >= at { i + inserted } else { i }).collect();
    idx.sort_unstable_by(|a, b| b.cmp(a));
    for i in idx { lines.remove(i); }
    let mut r = lines.join("\n");
    r.push('\n');
    Ok(r)
}

/// The numbers in the answer of `swaymsg -t get_workspaces`.
pub fn active(json: &str) -> Vec<u32> {
    let list: Vec<serde_json::Value> = serde_json::from_str(json).unwrap_or_default();
    let mut nums: Vec<u32> = list.iter().filter_map(|w| w.get("num")?.as_i64().and_then(|n| u32::try_from(n).ok())).collect();
    nums.sort_unstable();
    nums
}

#[cfg(test)]
mod tests {
    use super::*;
    const S: &str = "set $mod Mod4\nbindsym $mod+1 workspace number 1\nbindsym $mod+2 workspace number 2\nbindsym $mod+3 workspace number 3\nbindsym $mod+Shift+1 move container to workspace number 1\nbindsym $mod+Shift+2 move container to workspace number 2\nbindsym $mod+Shift+3 move container to workspace number 3\nbindsym $mod+f fullscreen\n";
    #[test] fn counts() { assert_eq!(count(S), 3); assert_eq!(count("x\n"), 0); }
    #[test] fn same_count_is_identical() { assert_eq!(set_count(S, 3).unwrap(), S); }
    #[test] fn removes_both_lines() {
        let r = set_count(S, 2).unwrap();
        assert_eq!(count(&r), 2);
        assert!(!r.contains("number 3") && r.contains("bindsym $mod+f fullscreen"));
    }
    #[test] fn adds_with_keys() {
        let r = set_count(S, 12).unwrap();
        assert_eq!(count(&r), 12);
        assert!(r.contains("bindsym $mod+0 workspace number 10\n") && r.contains("bindsym $mod+Ctrl+2 workspace number 12\n"));
        assert!(r.contains("bindsym $mod+Shift+0 move container to workspace number 10\n"));
        assert!(r.contains("bindsym $mod+Shift+Ctrl+2 move container to workspace number 12\n"));
        assert!(r.contains("bindsym $mod+f fullscreen\n"));
    }
    #[test] fn round_trip_keeps_the_rest() {
        let r = set_count(&set_count(S, 6).unwrap(), 3).unwrap();
        assert_eq!(count(&r), 3);
        assert_eq!(r.lines().count(), S.lines().count());
    }
    #[test] fn reads_the_active_ones() {
        assert_eq!(active(r#"[{"num":3},{"num":-1,"name":"web"},{"num":1}]"#), vec![1, 3]);
        assert!(active("no").is_empty());
    }
    #[test] fn limits() { assert!(set_count(S, 0).is_err()); assert!(set_count(S, 21).is_err()); }
}
