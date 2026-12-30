/// 数字、体积与时间的展示格式（与旧前端 utils.ts 保持一致）

pub fn format_size(mb: f64) -> String {
    if !mb.is_finite() || mb <= 0.0 {
        return "—".to_string();
    }
    if mb >= 1024.0 {
        format!("{:.2} GB", mb / 1024.0)
    } else if mb >= 1.0 {
        format!("{:.1} MB", mb)
    } else {
        format!("{:.0} KB", mb * 1024.0)
    }
}

pub fn format_number(n: u64) -> String {
    let digits = n.to_string();
    let mut out = String::with_capacity(digits.len() + digits.len() / 3);
    for (idx, ch) in digits.chars().enumerate() {
        if idx > 0 && (digits.len() - idx) % 3 == 0 {
            out.push(',');
        }
        out.push(ch);
    }
    out
}

pub fn relative_time(ms: Option<u64>) -> String {
    let Some(ms) = ms else {
        return "从未启动".to_string();
    };
    let now = crate::store::now_ms();
    let diff = now.saturating_sub(ms);
    if diff < 60_000 {
        "刚刚".to_string()
    } else if diff < 3_600_000 {
        format!("{} 分钟前", diff / 60_000)
    } else if diff < 86_400_000 {
        format!("{} 小时前", diff / 3_600_000)
    } else if diff < 7 * 86_400_000 {
        format!("{} 天前", diff / 86_400_000)
    } else {
        date_time(Some(ms))
    }
}

pub fn compact_time(ms: Option<u64>) -> String {
    let Some(ms) = ms else {
        return "从未启动".to_string();
    };
    let now = crate::store::now_ms();
    let diff = now.saturating_sub(ms);
    if diff < 60_000 {
        "刚刚".to_string()
    } else if diff < 3_600_000 {
        format!("{} 分钟前", diff / 60_000)
    } else if diff < 86_400_000 {
        format!("{} 小时前", diff / 3_600_000)
    } else if diff < 30 * 86_400_000 {
        format!("{} 天前", diff / 86_400_000)
    } else if diff < 365 * 86_400_000 {
        format!("{} 月前", diff / (30 * 86_400_000))
    } else {
        format!("{} 年前", diff / (365 * 86_400_000))
    }
}

pub fn date_time(ms: Option<u64>) -> String {
    let Some(ms) = ms else {
        return "—".to_string();
    };
    let secs = (ms / 1000) as i64 + local_offset_minutes() * 60;
    let days = secs.div_euclid(86_400);
    let rem = secs.rem_euclid(86_400);
    let (year, month, day) = civil_from_days(days);
    format!(
        "{:04}-{:02}-{:02} {:02}:{:02}",
        year,
        month,
        day,
        rem / 3600,
        (rem % 3600) / 60
    )
}

/// Howard Hinnant 的 civil_from_days 算法（1970-01-01 起的天数 → 年月日）
fn civil_from_days(days: i64) -> (i64, u32, u32) {
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (if m <= 2 { y + 1 } else { y }, m, d)
}

#[cfg(windows)]
fn local_offset_minutes() -> i64 {
    #[repr(C)]
    #[derive(Default)]
    struct SystemTime {
        year: u16,
        month: u16,
        day_of_week: u16,
        day: u16,
        hour: u16,
        minute: u16,
        second: u16,
        milliseconds: u16,
    }

    unsafe extern "system" {
        fn GetLocalTime(lp_system_time: *mut SystemTime);
        fn GetSystemTime(lp_system_time: *mut SystemTime);
    }

    let mut local = SystemTime::default();
    let mut utc = SystemTime::default();
    unsafe {
        GetLocalTime(&mut local);
        GetSystemTime(&mut utc);
    }
    let mut diff = (local.hour as i64 * 60 + local.minute as i64)
        - (utc.hour as i64 * 60 + utc.minute as i64);
    if diff > 720 {
        diff -= 1_440;
    }
    if diff < -720 {
        diff += 1_440;
    }
    diff
}

#[cfg(not(windows))]
fn local_offset_minutes() -> i64 {
    0
}
