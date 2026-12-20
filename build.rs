fn main() {
    println!("cargo:rerun-if-changed=assets/matte.ico");
    winresource::WindowsResource::new()
        .set_icon("assets/matte.ico")
        .set("FileDescription", "Matte")
        .set("ProductName", "Matte")
        .compile()
        .expect("Windows resource compiler");
}
