use std::env;
use std::path::PathBuf;
use std::process::Command;

fn main() {
  println!("cargo:rerun-if-changed=assets/app.rc");
  println!("cargo:rerun-if-changed=assets/app.manifest");
  println!("cargo:rerun-if-changed=assets/image-gallery.ico");

  let out_dir = PathBuf::from(env::var("OUT_DIR").expect("OUT_DIR not set"));
  let res_path = out_dir.join("app.res");

  // Compile Windows icon and PerMonitorV2 manifest into a .res object for MSVC link.exe
  let status = Command::new("llvm-rc")
    .args(["/fo"])
    .arg(&res_path)
    .arg("assets/app.rc")
    .status()
    .expect("failed to execute llvm-rc");

  if !status.success() {
    panic!("llvm-rc failed with status {status}");
  }

  println!("cargo:rustc-link-arg={}", res_path.display());
}
