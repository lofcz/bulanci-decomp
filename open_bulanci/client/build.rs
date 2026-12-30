use std::{env, fs, path::PathBuf};

const RT_ICON: u16 = 3;
const RT_GROUP_ICON: u16 = 14;
const ICON_ID: u16 = 1;
const ICON: &[u8] = include_bytes!("resources/bulanci.png");

fn resource(file: &mut Vec<u8>, kind: u16, id: u16, data: &[u8]) {
    const HEADER_SIZE: u32 = 32;
    const ORDINAL: u16 = u16::MAX;
    file.extend((data.len() as u32).to_le_bytes());
    file.extend(HEADER_SIZE.to_le_bytes());
    for field in [ORDINAL, kind, ORDINAL, id] {
        file.extend(field.to_le_bytes());
    }
    file.extend([0; 16]);
    file.extend(data);
    file.resize(file.len().next_multiple_of(4), 0);
}

fn main() {
    println!("cargo:rerun-if-changed=resources/bulanci.png");
    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows")
        || env::var("CARGO_CFG_TARGET_ENV").as_deref() != Ok("msvc")
    {
        return;
    }
    let mut group = Vec::new();
    let icon_count = 1u16;
    group.extend(0u16.to_le_bytes());
    group.extend(1u16.to_le_bytes());
    group.extend(icon_count.to_le_bytes());
    group.extend([32, 32, 0, 0]);
    group.extend(1u16.to_le_bytes());
    group.extend(32u16.to_le_bytes());
    group.extend((ICON.len() as u32).to_le_bytes());
    group.extend(ICON_ID.to_le_bytes());
    let mut file = Vec::new();
    resource(&mut file, 0, 0, &[]);
    resource(&mut file, RT_ICON, ICON_ID, ICON);
    resource(&mut file, RT_GROUP_ICON, ICON_ID, &group);
    let output = PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("bulanci.res");
    fs::write(&output, file).unwrap();
    println!(
        "cargo:rustc-link-arg-bin=bulanci_client={}",
        output.display()
    );
}
