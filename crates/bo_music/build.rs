fn main() {
    println!("cargo:rerun-if-changed=app-icon.rc");
    println!("cargo:rerun-if-changed=../../assets/bo_music.ico");

    embed_resource::compile_for("app-icon.rc", ["bo-music"], embed_resource::NONE)
        .manifest_required()
        .expect("failed to embed the Windows application icon");
}
