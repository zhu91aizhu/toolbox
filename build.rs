fn main() {
    println!("cargo:rerun-if-changed=assets/icon.ico");

    // 仅 Windows 目标需要嵌入 .ico 资源；其它平台直接跳过
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }

    let mut res = winresource::WindowsResource::new();
    res.set_icon("assets/icon.ico")
        .set("ProductName", "MZX Toolbox")
        .set("FileDescription", "便携工具管理器");

    // 图标/元数据是可选增强，失败时不让整个构建挂掉
    if let Err(error) = res.compile() {
        println!("cargo:warning=嵌入 exe 图标失败: {error}");
    }
}
