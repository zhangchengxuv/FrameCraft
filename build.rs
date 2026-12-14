fn main() {
    // Windows 平台为可执行文件嵌入应用图标
    #[cfg(target_os = "windows")]
    {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("build/icon.ico");
        res.set("ProductName", "FrameCraft");
        res.set("FileDescription", "FrameCraft - 纯 Rust 摄影边框、水印与朋友圈防压缩工具");
        let _ = res.compile();
    }
}
