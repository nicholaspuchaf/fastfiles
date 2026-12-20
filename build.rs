fn main() {
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        println!("cargo:rerun-if-changed=rustfiles.rc");
        println!("cargo:rerun-if-changed=packaging/windows/rustfiles.ico");
        embed_resource::compile("rustfiles.rc", embed_resource::NONE)
            .manifest_required()
            .expect("Failed to embed Rustfiles icon");
    }
}
