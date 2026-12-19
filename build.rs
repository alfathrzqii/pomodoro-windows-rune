fn main() {
    #[cfg(windows)]
    {
        let mut res = winresource::WindowsResource::new();
        res.set_icon_with_id("assets/icon.ico", "1");
        res.set("ProductName", "Pomodorune");
        res.set(
            "FileDescription",
            "Pomodorune — Native GPU-rendered Pomodoro timer for Windows",
        );
        if let Err(err) = res.compile() {
            println!("cargo:warning=Failed to embed Windows icon resource: {err}");
        }
    }
    println!("cargo:rerun-if-changed=assets/icon.ico");
}
