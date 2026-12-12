fn main() -> Result<(), Box<dyn std::error::Error>> {
    let options = leptos_i18n_build::ParseOptions::new().interpolate_display(true);
    let config = leptos_i18n_build::Config::new("en")?
        .add_locale("ja")?
        .parse_options(options);
    let translations = leptos_i18n_build::TranslationsInfos::parse(config)?;
    translations.emit_diagnostics();
    translations.rerun_if_locales_changed();
    translations.generate_i18n_module(
        std::path::PathBuf::from(std::env::var_os("OUT_DIR").unwrap()).join("i18n"),
    )?;

    Ok(())
}
