use gpui::{Background, LinearColorStop, Rgba, linear_gradient, rgb, rgba};

/// 界面字体（Windows 上优先使用系统中文界面字体）
pub const FONT_FAMILY: &str = "Microsoft YaHei UI";
/// 等宽字体（路径展示）
pub const MONO_FAMILY: &str = "Cascadia Code";

pub fn bg() -> Rgba {
    rgb(0x0b0e14)
}

pub fn sidebar_bg() -> Rgba {
    rgba(0x0f131cff)
}

pub fn modal_bg() -> Rgba {
    rgb(0x151b2a)
}

pub fn panel_bg() -> Rgba {
    rgba(0xffffff08)
}

pub fn card_bg() -> Rgba {
    rgba(0xffffff0d)
}

pub fn border() -> Rgba {
    rgba(0xffffff14)
}

pub fn border_strong() -> Rgba {
    rgba(0xffffff24)
}

pub fn text() -> Rgba {
    rgb(0xe8ecf4)
}

pub fn text2() -> Rgba {
    rgb(0xa7b0c3)
}

pub fn text3() -> Rgba {
    rgb(0x6b7488)
}

pub fn accent() -> Rgba {
    rgb(0x6366f1)
}

pub fn accent2() -> Rgba {
    rgb(0x8b5cf6)
}

pub fn accent_text() -> Rgba {
    rgb(0xc7cdff)
}

pub fn success() -> Rgba {
    rgb(0x34d399)
}

pub fn warning() -> Rgba {
    rgb(0xfbbf24)
}

pub fn danger() -> Rgba {
    rgb(0xf87171)
}

/// 品牌渐变
pub fn brand_gradient() -> Background {
    gradient(0x6366f1, 0x8b5cf6)
}

pub fn gradient(from: u32, to: u32) -> Background {
    linear_gradient(
        135.0,
        LinearColorStop {
            color: rgb(from).into(),
            percentage: 0.0,
        },
        LinearColorStop {
            color: rgb(to).into(),
            percentage: 1.0,
        },
    )
}

pub const GRADIENTS: [(u32, u32); 8] = [
    (0x6366f1, 0x8b5cf6),
    (0x0ea5e9, 0x22d3ee),
    (0xf59e0b, 0xf97316),
    (0x10b981, 0x34d399),
    (0xec4899, 0xf472b6),
    (0xef4444, 0xf87171),
    (0x8b5cf6, 0xd946ef),
    (0x14b8a6, 0x2dd4bf),
];

pub fn category_index(category: &str) -> usize {
    let mut hash: u32 = 0;
    for ch in category.chars() {
        hash = hash
            .wrapping_mul(31)
            .wrapping_add(ch as u32);
    }
    (hash % GRADIENTS.len() as u32) as usize
}

/// 分类对应的头像渐变
pub fn category_gradient(category: &str) -> Background {
    let (from, to) = GRADIENTS[category_index(category)];
    gradient(from, to)
}

/// 分类对应的主色（进度条等）
pub fn category_color(category: &str) -> Rgba {
    rgb(GRADIENTS[category_index(category)].0)
}
