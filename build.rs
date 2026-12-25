fn main() {
    #[cfg(windows)]
    {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("assets/icon.ico")
            .set("ProductName", "TiMouse")
            .set("LegalCopyright", "Credit: Nam Hùng")
            .set("FileDescription", "TiMouse input remapper");
        res.compile().expect("embed Windows resources");
    }
}
