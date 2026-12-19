//! Contrato de la capa Amphion inyectada en el Web Player de Spotify.

const BRIDGE: &str = include_str!("../src/bridge.js");

#[test]
fn capa_amphion_sin_servidor_local() {
    assert!(!BRIDGE.contains("127.0.0.1:4567"));
}

#[test]
fn boton_de_ajustes_presente() {
    assert!(BRIDGE.contains("amphion-premium-pill-btn"));
    assert!(BRIDGE.contains("const PREMIUM_LABEL = 'Amphion';"));
}

#[test]
fn barra_de_reproduccion_presente() {
    assert!(BRIDGE.contains("amphion-spotify-premium-toolbar"));
    assert!(BRIDGE.contains("SVG_TOOLBAR_PLAY"));
    assert!(BRIDGE.contains("SVG_TOOLBAR_SHUFFLE"));
}

#[test]
fn guardian_de_anuncios_presente() {
    assert!(BRIDGE.contains("startAdGuard"));
    assert!(BRIDGE.contains("skipAdvertisement"));
    assert!(BRIDGE.contains("volume-bar-toggle-mute-button"));
    assert!(BRIDGE.contains("context-item-info-ad"));
}

#[test]
fn motor_de_temas_presente() {
    assert!(BRIDGE.contains("amphion-theme"));
    assert!(BRIDGE.contains("applyTheme"));
    assert!(BRIDGE.contains("THEMES"));
}

#[test]
fn panel_de_ajustes_sin_datos_inventados() {
    // Nada de calidad 320 kbps: el Web Player no la ofrece.
    assert!(!BRIDGE.contains("320 kbps"));
    // No hay gapless ni normalización implementados por Amphion.
    assert!(!BRIDGE.contains("Gapless"));
    assert!(!BRIDGE.contains("Normalización de volumen"));
    // La cuenta se lee del DOM, no se escribe a mano.
    assert!(!BRIDGE.contains("Darwin Pinargote"));
    assert!(BRIDGE.contains("user-widget-link"));
}

#[test]
fn estado_del_panel_es_verificable() {
    assert!(BRIDGE.contains("window.__AMPHION_ADBLOCK__"));
    assert!(BRIDGE.contains("readNowPlaying"));
    assert!(BRIDGE.contains("refreshSettingsStatus"));
    assert!(BRIDGE.contains("amphion-st-endpoints"));
}

#[test]
fn incluye_temas_dopaminicos() {
    for tema in ["cyberpunk", "synthwave", "vaporwave", "miami", "limepunch", "magma", "aurora", "bubblegum", "electric", "tropical"] {
        assert!(BRIDGE.contains(tema), "falta el tema {tema}");
    }
}

#[test]
fn fondo_personalizado_presente() {
    assert!(BRIDGE.contains("amphion-wallpaper-layer"));
    assert!(BRIDGE.contains("amphion-wallpaper-veil"));
    assert!(BRIDGE.contains("data-amphion-glass"));
    assert!(BRIDGE.contains("downscaleToDataUrl"));
    assert!(BRIDGE.contains("WALLPAPER_MAX_SIDE"));
}

#[test]
fn corrige_desborde_de_la_cola() {
    // El encabezado "Siguiente en la fila de reproducción" desbordaba el viewport.
    assert!(BRIDGE.contains("div:has(> h2 + button)"));
    assert!(BRIDGE.contains("overflow-wrap: anywhere"));
}

#[test]
fn spotdown_conectado_con_navegador() {
    assert!(BRIDGE.contains("spotdown.org"));
    assert!(BRIDGE.contains("SVG_TOOLBAR_SPOTDOWN"));
    assert!(BRIDGE.contains("openSpotDown"));
    assert!(BRIDGE.contains("amphion-spotdown-btn"));
    assert!(BRIDGE.contains("amphion-spotdown-toolbar-btn"));
}

// ============================================================
// ZEUS v2 — SpotDown Multi-Servicio · Badge · Atajo · Tooltip
// ============================================================
#[test]
fn spotdown_zeus_v2_multi_servicio() {
    // Catálogo de servicios (Zeus Blindspot #6 — como Sakukelly Linux)
    assert!(BRIDGE.contains("SPOTDOWN_SERVICES"));
    assert!(BRIDGE.contains("SoundLoaders"));
    assert!(BRIDGE.contains("SpotMate"));
    assert!(BRIDGE.contains("soundloaders.app"));
    assert!(BRIDGE.contains("spotmate.online"));
    // Panel selector de servicio
    assert!(BRIDGE.contains("openServicePanel"));
    assert!(BRIDGE.contains("amphion-service-panel"));
}

#[test]
fn spotdown_zeus_v2_badge_pulsante() {
    // Badge animado cuando hay canción activa (Zeus Blindspots #1 & #6)
    assert!(BRIDGE.contains("amphion-spotdown-pulse"));
    assert!(BRIDGE.contains("updateSpotDownBadge"));
    assert!(BRIDGE.contains("data-active"));
}

#[test]
fn spotdown_zeus_v2_atajo_teclado() {
    // Atajo global Alt+D (Zeus Blindspot #4)
    assert!(BRIDGE.contains("e.altKey"));
    assert!(BRIDGE.contains("key === 'd'"));
}

#[test]
fn spotdown_zeus_v2_animacion_exito() {
    // Animación visual post-click (Zeus Blindspot #3)
    assert!(BRIDGE.contains("triggerSpotDownSuccess"));
    assert!(BRIDGE.contains("amphion-success-flash"));
    assert!(BRIDGE.contains("amphion-spotdown-success-ring"));
}

#[test]
fn spotdown_zeus_v2_tooltip_hover() {
    // Tooltip con URL preview (Zeus Blindspot #2)
    assert!(BRIDGE.contains("amphion-spotdown-tooltip"));
}

#[test]
fn spotdown_zeus_v2_context_menu() {
    // Context menu en tracklist rows (Zeus Blindspot #5)
    assert!(BRIDGE.contains("amphion-ctx-menu"));
    assert!(BRIDGE.contains("injectTracklistContextMenu"));
    assert!(BRIDGE.contains("amphion-ctx-open"));
    assert!(BRIDGE.contains("contextmenu"));
}

#[test]
fn identidad_de_ventana_y_arranque_streaming() {
    let cdp = include_str!("../src/cdp.rs");
    let desktop = include_str!("../assets/amphion.desktop");
    let build = include_str!("../scripts/build_deb.sh");
    assert!(cdp.contains("--class=amphion"));
    assert!(desktop.contains("StartupWMClass=amphion"));
    assert!(build.contains("assets/amphion-icon.svg"));
    assert!(BRIDGE.contains("startAdGuard();"));
    assert!(BRIDGE.contains("startPremiumPromoBlocker();"));
}

#[test]
fn reproductor_local_eliminado_y_streaming_conservado() {
    for removed in [
        "LocalPlayer",
        "localPlayer",
        "amphion-local-player",
        "amphion-local-btn",
        "amphion-lp-mini",
        "showDirectoryPicker",
        "amphion_music_db",
        "Alt+L",
        "AmphionLocalArtwork",
    ] {
        assert!(!BRIDGE.contains(removed), "quedó una referencia local: {removed}");
    }
    assert!(BRIDGE.contains("mode: \"streaming_pure\""));
    assert!(BRIDGE.contains("s.player.resume()"));
    assert!(BRIDGE.contains("s.player.pause()"));
    assert!(BRIDGE.contains("s.player.skipToNext()"));
}

#[test]
fn spotdown_abre_una_sola_pestana() {
    // Deduplicación inmediata para clics/atajos repetidos.
    assert!(BRIDGE.contains("lastExternalUrl"));
    assert!(BRIDGE.contains("now - lastExternalAt < 1500"));
    // Un solo mecanismo por apertura: binding nativo con retorno temprano.
    assert!(BRIDGE.contains(
        "window.__mintPlayerPost(JSON.stringify({ action: 'open_url', url }));\n        return;"
    ));
}

#[test]
fn bloquea_promociones_premium_del_web_player() {
    assert!(BRIDGE.contains("PREMIUM_PROMO_SELECTORS"));
    assert!(BRIDGE.contains("[data-amphion-premium-blocked]"));
    assert!(BRIDGE.contains("upsell-banner"));
    assert!(BRIDGE.contains("startPremiumPromoBlocker"));
    assert!(BRIDGE.contains("MutationObserver"));
    assert!(BRIDGE.contains("premiumGuard"));
    // Nunca debe ocultar el modal de ajustes, la lista ni la cabecera del álbum.
    assert!(BRIDGE.contains("#amphion-modal-backdrop"));
    assert!(BRIDGE.contains("[data-testid=\"tracklist-row\"]"));
    assert!(BRIDGE.contains("[data-testid=\"entityTitle\"]"));
}

#[test]
fn bloquea_modal_quicksilver_y_libera_el_foco() {
    assert!(BRIDGE.contains("PREMIUM_PROMO_IFRAME_SELECTOR"));
    assert!(BRIDGE.contains("[data-testid=\"inAppMessageIframe\"]"));
    assert!(BRIDGE.contains("[data-testid=\"inAppMessageContainer\"]"));
    assert!(BRIDGE.contains("blockPremiumInAppMessage"));
    assert!(BRIDGE.contains("blockPremiumPromoIframes"));
    assert!(BRIDGE.contains("releaseBlockedModalLock"));
    assert!(BRIDGE.contains(".ReactModal__Overlay"));
    assert!(BRIDGE.contains("ReactModal__Body--open"));
    // El texto del cartel vive dentro del iframe srcdoc, no en el DOM raíz.
    assert!(BRIDGE.contains("srcdoc"));
    assert!(BRIDGE.contains("contentDocument"));
}

#[test]
fn observer_premium_cubre_portales_fuera_de_main() {
    assert!(BRIDGE.contains("observer.observe(document.documentElement || document.body"));
    assert!(BRIDGE.contains("attributeFilter: ['srcdoc', 'src']"));
    // Los modales de Spotify se montan en portales fuera de #main.
    assert!(!BRIDGE.contains("main.contains(el)"));
    assert!(!BRIDGE.contains("const target = document.querySelector('#main') || document.body;"));
}

#[test]
fn cambiar_tema_no_muestra_toast() {
    assert!(!BRIDGE.contains("Tema aplicado:"));
    // El tema se sigue aplicando y persistiendo entre sesiones.
    assert!(BRIDGE.contains("applyTheme(localStorage.getItem(THEME_STORAGE_KEY) || 'classic', true)"));
    assert!(BRIDGE.contains("THEME_STORAGE_KEY"));
}
