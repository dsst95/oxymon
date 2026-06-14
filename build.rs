use std::env;
use std::fs::File;
use std::io::Write;
use std::path::PathBuf;

fn main() {
  // Determine the output directory for the build script
  let out = &PathBuf::from(env::var_os("OUT_DIR").unwrap());

  // Copy the memory.x file to the output directory so the linker can find it
  File::create(out.join("memory.x"))
      .unwrap()
      .write_all(include_bytes!("memory.x"))
      .unwrap();

  // Tell Cargo to link the memory.x file and where to find it
  println!("cargo:rustc-link-search={}", out.display());

  // Tell Cargo to rerun this build script if the memory.x file changes
  println!("cargo:rerun-if-changed=memory.x");

  println!("cargo:rustc-link-arg-bins=--nmagic");
  println!("cargo:rustc-link-arg-bins=-Tlink.x");
  println!("cargo:rustc-link-arg-bins=-Tdefmt.x");

  let slint_config = slint_build::CompilerConfiguration::new()
      .embed_resources(slint_build::EmbedResourcesKind::EmbedForSoftwareRenderer);
  slint_build::compile_with_config("ui/mainWindow.slint", slint_config).unwrap();
}
