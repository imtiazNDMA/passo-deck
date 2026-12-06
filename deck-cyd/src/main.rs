use deck_core::obd::Pid;

fn main() {
    // Required once at start-up so ESP-IDF's runtime patches are linked in.
    esp_idf_svc::sys::link_patches();
    esp_idf_svc::log::EspLogger::initialize_default();

    log::info!("Passo Deck booting (deck-cyd {})", env!("CARGO_PKG_VERSION"));
    // Proves deck-core links into the firmware; the week-1 Bluetooth test
    // will send this request to the ELM327 instead of just logging it.
    log::info!("First request will be {:?}", Pid::EngineRpm.request());
}
