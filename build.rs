fn main() {
    println!("cargo:rerun-if-changed=ui/main.slint");
    println!("cargo:rerun-if-changed=ui/theme.slint");
    println!("cargo:rerun-if-changed=assets/snappergui.svg");
    slint_build::compile("ui/main.slint").expect("compile Slint UI");
}
