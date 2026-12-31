use std::cell::RefCell;

use gpui::{Background, LinearColorStop, Pixels, Rgba, linear_gradient, px, rgb, rgba};

/// 界面字体（Windows 上优先使用系统中文界面字体）
pub const FONT_FAMILY: &str = "Microsoft YaHei UI";
/// 等宽字体（路径展示）
pub const MONO_FAMILY: &str = "Cascadia Code";

/// 主题模式
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ThemeMode {
    Dark,
    Light,
}

/// 强调色预设
pub struct AccentPreset {
    pub id: &'static str,
    pub label: &'static str,
    pub color: u32,
}

pub const ACCENTS: [AccentPreset; 5] = [
    AccentPreset {
        id: "indigo",
        label: "靛蓝",
        color: 0x6366f1,
    },
    AccentPreset {
        id: "violet",
        label: "紫罗兰",
        color: 0x8b5cf6,
    },
    AccentPreset {
        id: "sky",
        label: "天蓝",
        color: 0x0ea5e9,
    },
    AccentPreset {
        id: "emerald",
        label: "翡翠",
        color: 0x10b981,
    },
    AccentPreset {
        id: "rose",
        label: "玫瑰",
        color: 0xec4899,
    },
];

pub fn accent_preset(id: &str) -> &'static AccentPreset {
    ACCENTS
        .iter()
        .find(|preset| preset.id == id)
        .unwrap_or(&ACCENTS[0])
}

/// 界面密度预设（缩放系数：字体与间距一起缩放）
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Density {
    Compact,
    Standard,
    Comfortable,
}

pub const DENSITIES: [(Density, &'static str, f32); 3] = [
    (Density::Compact, "紧凑", 0.9),
    (Density::Standard, "标准", 1.0),
    (Density::Comfortable, "宽松", 1.15),
];

pub fn density_scale(id: &str) -> f32 {
    DENSITIES
        .iter()
        .find(|(_, key, _)| *key == id)
        .map(|(_, _, scale)| *scale)
        .unwrap_or(1.0)
}

/// 运行时调色板（主题变化时整份替换，渲染期间只读）
#[derive(Clone, Copy)]
struct Palette {
    mode: ThemeMode,
    accent: u32,
    scale: f32,
}

thread_local! {
    static PALETTE: RefCell<Palette> = RefCell::new(Palette {
        mode: ThemeMode::Dark,
        accent: 0x6366f1,
        scale: 1.0,
    });
}

/// 应用主题：模式、强调色、密度缩放系数
pub fn apply(mode: ThemeMode, accent: u32, scale: f32) {
    PALETTE.with(|slot| {
        *slot.borrow_mut() = Palette {
            mode,
            accent,
            scale,
        }
    });
}

fn is_dark() -> bool {
    PALETTE.with(|slot| slot.borrow().mode == ThemeMode::Dark)
}

fn accent_rgb() -> Rgba {
    PALETTE.with(|slot| rgb(slot.borrow().accent))
}

fn mix(a: Rgba, b: Rgba, t: f32) -> Rgba {
    Rgba {
        r: a.r + (b.r - a.r) * t,
        g: a.g + (b.g - a.g) * t,
        b: a.b + (b.b - a.b) * t,
        a: a.a + (b.a - a.a) * t,
    }
}

/// 密度缩放后的像素值（字体与间距统一缩放）
pub fn dpx(n: f32) -> Pixels {
    px(n * PALETTE.with(|slot| slot.borrow().scale))
}

/// 主题感知的悬浮/卡片等半透明底色：暗色用白色、亮色用黑色
pub fn overlay(alpha: u32) -> Rgba {
    let base = if is_dark() { 0xffffff } else { 0x000000 };
    rgba((base << 8) | alpha)
}

/// 强调色带指定透明度（跟随所选强调色）
pub fn accent_alpha(alpha: u32) -> Rgba {
    let accent = PALETTE.with(|slot| slot.borrow().accent);
    rgba((accent << 8) | alpha)
}

/// 路径等代码区块的暗色内嵌底
pub fn inset() -> Rgba {
    if is_dark() {
        rgba(0x00000040)
    } else {
        rgba(0x00000008)
    }
}

pub fn bg() -> Rgba {
    if is_dark() {
        rgb(0x0b0e14)
    } else {
        rgb(0xf3f5fa)
    }
}

pub fn sidebar_bg() -> Rgba {
    if is_dark() {
        rgba(0x0f131cff)
    } else {
        rgb(0xe9ecf3)
    }
}

pub fn modal_bg() -> Rgba {
    if is_dark() {
        rgb(0x151b2a)
    } else {
        rgb(0xffffff)
    }
}

pub fn panel_bg() -> Rgba {
    if is_dark() {
        rgba(0xffffff08)
    } else {
        rgb(0xffffff)
    }
}

pub fn card_bg() -> Rgba {
    if is_dark() {
        rgba(0xffffff0d)
    } else {
        rgb(0xffffff)
    }
}

pub fn border() -> Rgba {
    if is_dark() {
        rgba(0xffffff14)
    } else {
        rgba(0x00000014)
    }
}

pub fn border_strong() -> Rgba {
    if is_dark() {
        rgba(0xffffff24)
    } else {
        rgba(0x00000024)
    }
}

pub fn text() -> Rgba {
    if is_dark() {
        rgb(0xe8ecf4)
    } else {
        rgb(0x1b2432)
    }
}

pub fn text2() -> Rgba {
    if is_dark() {
        rgb(0xa7b0c3)
    } else {
        rgb(0x4b5568)
    }
}

pub fn text3() -> Rgba {
    if is_dark() {
        rgb(0x6b7488)
    } else {
        rgb(0x8a94a8)
    }
}

pub fn accent() -> Rgba {
    accent_rgb()
}

pub fn accent2() -> Rgba {
    mix(accent_rgb(), rgb(0x8b5cf6), 0.5)
}

/// 强调色对应的可读文字色（暗色提亮、亮色压暗）
pub fn accent_text() -> Rgba {
    if is_dark() {
        mix(accent_rgb(), rgb(0xffffff), 0.5)
    } else {
        mix(accent_rgb(), rgb(0x000000), 0.35)
    }
}

/// 标签文字（暗色用浅紫、亮色用深紫）
pub fn tag_text() -> Rgba {
    if is_dark() {
        rgb(0xc4b5fd)
    } else {
        rgb(0x6d28d9)
    }
}

/// 警示横幅文字（暗色用浅黄、亮色用深琥珀）
pub fn warning_text() -> Rgba {
    if is_dark() {
        rgb(0xfcd34d)
    } else {
        rgb(0xb45309)
    }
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

/// 品牌渐变（跟随强调色）
pub fn brand_gradient() -> Background {
    let accent = accent_rgb();
    let to = if is_dark() {
        mix(accent, rgb(0xffffff), 0.35)
    } else {
        mix(accent, rgb(0x000000), 0.25)
    };
    gradient_rgba(accent, to)
}

pub fn gradient(from: u32, to: u32) -> Background {
    gradient_rgba(rgb(from), rgb(to))
}

fn gradient_rgba(from: Rgba, to: Rgba) -> Background {
    linear_gradient(
        135.0,
        LinearColorStop {
            color: from.into(),
            percentage: 0.0,
        },
        LinearColorStop {
            color: to.into(),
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
