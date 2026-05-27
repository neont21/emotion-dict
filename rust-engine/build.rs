use std::env;
use std::path::PathBuf;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let proto_file = "../proto/emotion_search.proto";

    println!("cargo:rerun-if-changed={}", proto_file);

    let out_dir = PathBuf::from(env::var("OUT_DIR").unwrap());

    tonic_prost_build::configure()
        // 실무적 요구사항: Serde 역/직렬화 매크로를 자동 생성된 코드에 주입
        .type_attribute(".", "#[derive(serde::Serialize, serde::Deserialize)]")
        .file_descriptor_set_path(out_dir.join("emotion_descriptor.bin"))
        .compile_protos(&[proto_file], &["../proto"])?;

    Ok(())
}