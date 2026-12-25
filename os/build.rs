use std::fs::{File, read_dir};
use std::io::{Result, Write};

fn main() {
    println!("cargo:rerun-if-changed=../user/src/");
    println!("cargo:rerun-if-changed={}", TARGET_PATH);
    insert_app_data().unwrap();
}

static TARGET_PATH: &str = "../user/target/riscv64gc-unknown-none-elf/release/";

fn insert_app_data() -> Result<()> {
    let mut apps = Vec::new();
    for entry in read_dir("../user/src/bin")? {
        let entry = entry?;
        let path = entry.path();
        if entry.file_type()?.is_file() && path.extension().is_some_and(|ext| ext == "rs") {
            apps.push(path.file_stem().unwrap().to_str().unwrap().to_owned());
        }
    }
    apps.sort();
    assert!(!apps.is_empty(), "no user applications found");

    let mut f = File::create("src/link_app.S")?;
    writeln!(f, r#"
    .section .data
    .balign 8
    .global _num_app
_num_app:
    .quad {}"#, apps.len())?;

    for i in 0..apps.len() {
        writeln!(f, "    .quad app_{}_start", i)?;
    }
    writeln!(f, "    .quad app_{}_end", apps.len() - 1)?;

    writeln!(f, "    .global _app_names\n_app_names:")?;
    for app in &apps {
        writeln!(f, "    .string \"{}\"", app)?;
    }

    for (idx, app) in apps.iter().enumerate() {
        writeln!(f, r#"
    .section .data
    .global app_{0}_start
    .global app_{0}_end
    .balign 8
app_{0}_start:
    .incbin "{2}{1}"
app_{0}_end:"#, idx, app, TARGET_PATH)?;
    }
    Ok(())
}
