fn main(){
 let obj=std::env::var("OUT_DIR").unwrap()+"/mem.o";
 assert!(std::process::Command::new("cc").args(["-c","mem.c","-o",&obj]).status().unwrap().success());
 println!("cargo:rustc-link-arg={obj}");
 println!("cargo:rerun-if-changed=mem.c");
}
