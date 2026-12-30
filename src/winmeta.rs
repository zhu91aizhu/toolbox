use std::fs;
use std::path::Path;

/// 从 exe 资源中解析出的信息
#[derive(Debug, Default)]
pub struct ExeInfo {
    pub name: Option<String>,
    pub version: Option<String>,
    pub description: Option<String>,
    /// 完整的 .ico 文件字节（可直接落盘）
    pub icon: Option<Vec<u8>>,
}

/// 读取 exe 的版本信息与图标资源；非 PE 文件返回 None
pub fn inspect(path: &Path) -> Option<ExeInfo> {
    let bytes = fs::read(path).ok()?;
    let (name, version, description, icon) = read_resources(&bytes)?;
    Some(ExeInfo {
        name,
        version,
        description,
        icon,
    })
}

type Raw = (
    Option<String>,
    Option<String>,
    Option<String>,
    Option<Vec<u8>>,
);

/// pe32 / pe64 的 trait 不同，用宏复用同一段解析逻辑
macro_rules! read_from {
    ($pe:expr) => {{
        use pelite::pe32::Pe as _;
        use pelite::pe64::Pe as _;

        match $pe.resources() {
            Ok(resources) => {
                let mut name = None;
                let mut version = None;
                let mut description = None;
                if let Ok(info) = resources.version_info() {
                    if let Some(lang) = info.translation().first().copied() {
                        name = info
                            .value(lang, "ProductName")
                            .or_else(|| info.value(lang, "FileDescription"));
                        version = info.value(lang, "FileVersion");
                        description = info.value(lang, "FileDescription");
                    }
                    if version.is_none() {
                        version = info.fixed().map(|fixed| {
                            format_version(fixed.dwFileVersionMS, fixed.dwFileVersionLS)
                        });
                    }
                }
                // 取第一组图标资源并重组成标准 .ico 文件
                let icon = resources
                    .icons()
                    .filter_map(Result::ok)
                    .find_map(|(_, group)| {
                        let mut buffer = Vec::new();
                        group.write(&mut buffer).ok().map(|_| buffer)
                    });
                Some((name, version, description, icon))
            }
            Err(_) => None,
        }
    }};
}

fn read_resources(bytes: &[u8]) -> Option<Raw> {
    if let Ok(pe) = pelite::pe64::PeFile::from_bytes(bytes) {
        if let Some(raw) = read_from!(pe) {
            return Some(raw);
        }
    }
    if let Ok(pe) = pelite::pe32::PeFile::from_bytes(bytes) {
        if let Some(raw) = read_from!(pe) {
            return Some(raw);
        }
    }
    None
}

fn format_version(ms: u32, ls: u32) -> String {
    let parts = [ms >> 16, ms & 0xFFFF, ls >> 16, ls & 0xFFFF];
    if parts[2] == 0 && parts[3] == 0 {
        format!("{}.{}", parts[0], parts[1])
    } else {
        format!("{}.{}.{}.{}", parts[0], parts[1], parts[2], parts[3])
    }
}
