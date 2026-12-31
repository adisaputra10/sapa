//! Compiles translations and embeds the icon and version information in
//! Windows executables.

fn main() {
    fastframe_i18n::build::compile_catalogs("assets/i18n");
    telegram_keys();

    #[cfg(windows)]
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        println!("cargo:rerun-if-changed=packaging/windows/sapa.ico");
        let mut resource = winresource::WindowsResource::new();
        resource
            .set_icon("packaging/windows/sapa.ico")
            .set("ProductName", "Sapa")
            .set("FileDescription", "Sapa");
        if let Err(error) = resource.compile() {
            println!("cargo:warning=Windows resources not embedded: {error}");
        }
    }
}

/// Embeds the Telegram `api_id` and `api_hash` of whoever builds, so the people
/// using that build sign in with their phone number alone. They come from
/// `telegram.keys`, which is never committed. `SAPA_TG_ID` and `SAPA_TG_HASH`
/// set in the environment win over the file.
fn telegram_keys() {
    println!("cargo:rerun-if-changed=telegram.keys");
    let file = std::fs::read_to_string("telegram.keys").unwrap_or_default();
    for key in ["SAPA_TG_ID", "SAPA_TG_HASH"] {
        println!("cargo:rerun-if-env-changed={key}");
        if std::env::var_os(key).is_some() {
            continue;
        }
        let value = file
            .lines()
            .filter_map(|line| line.split_once('='))
            .find(|(name, _)| name.trim() == key)
            .map(|(_, value)| value.trim());
        if let Some(value) = value.filter(|value| !value.is_empty()) {
            println!("cargo:rustc-env={key}={value}");
        }
    }
}
