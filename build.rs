use cargo_toml::Manifest;

fn main() -> Result<(), ()> {
    let manifest = Manifest::from_path("Cargo.toml").expect("Could not open Cargo.toml");
    let app_id = manifest
        .package()
        .metadata
        .as_ref()
        .and_then(|metadata| metadata.get("bundle"))
        .and_then(|bundle| bundle.get("identifier"))
        .and_then(|identifier| identifier.as_str())
        .expect("Missing package.metadata.bundle.identifier");
    println!("cargo:rustc-env=APP_ID={app_id}");

    #[cfg(target_os = "windows")]
    windows::build()?;

    println!("cargo:rerun-if-changed=Cargo.toml");
    println!("cargo:rerun-if-changed=locales");
    println!("cargo:rerun-if-changed=assets/icon.png");

    Ok(())
}

#[cfg(target_os = "windows")]
mod windows {
    use ico::{IconDir, IconDirEntry, IconImage, ResourceType};
    use std::{fs::File, path::Path};

    pub fn build() -> Result<(), ()> {
        let png_path = Path::new("assets/icon.png");
        let ico_path = Path::new("package/windows/icon.ico");

        if let Err(e) = convert_png_to_ico(png_path, ico_path) {
            eprintln!("⚠️ Failed to convert PNG to ICO: {e}");
            return Err(());
        }

        let mut res = winres::WindowsResource::new();
        res.set_icon(ico_path.to_str().unwrap());
        res.set_manifest_file("package/windows/manifest.xml");

        if let Err(e) = res.compile() {
            eprintln!("⚠️ Failed to package Windows resources: {e}");
            return Err(());
        }

        Ok(())
    }

    fn convert_png_to_ico(src: &Path, dst: &Path) -> Result<(), String> {
        let img = image::open(src).map_err(|e| e.to_string())?;
        let rgba = img.to_rgba8();

        let mut icon_dir = IconDir::new(ResourceType::Icon);
        let entry = IconImage::from_rgba_data(img.width(), img.height(), rgba.into_raw());
        icon_dir.add_entry(IconDirEntry::encode(&entry).map_err(|e| e.to_string())?);

        let mut file = File::create(dst).map_err(|e| e.to_string())?;
        icon_dir.write(&mut file).map_err(|e| e.to_string())
    }
}
