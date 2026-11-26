use planty_open_garden::OpenGarden;

// Native target
#[cfg(not(target_arch = "wasm32"))]
fn main() -> eframe::Result {
    env_logger::init();

    let native_options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([400.0, 300.0])
            .with_min_inner_size([300.0, 220.0])
            .with_icon(
                eframe::icon_data::from_png_bytes(
                    &include_bytes!("../assets/favicon-512x512.png")[..],
                )
                .expect("Failed to load icon"),
            ),
        ..Default::default()
    };
    eframe::run_native(
        "Open Garden",
        native_options,
        Box::new(|cc| Ok(Box::new(OpenGarden::new(cc)))),
    )
}

// Web target
#[cfg(target_arch = "wasm32")]
fn main() {
    use eframe::wasm_bindgen::JsCast as _;

    eframe::WebLogger::init(log::LevelFilter::Debug).ok();

    wasm_bindgen_futures::spawn_local(async {
        let document = web_sys::window()
            .expect("No window")
            .document()
            .expect("No document");

        let canvas = document
            .get_element_by_id("canvas")
            .expect("Failed to find canvas")
            .dyn_into::<web_sys::HtmlCanvasElement>()
            .expect("canvas was not a HtmlCanvasElement");

        let result = eframe::WebRunner::new()
            .start(
                canvas,
                eframe::WebOptions::default(),
                Box::new(|cc| Ok(Box::new(OpenGarden::new(cc)))),
            )
            .await;
        if let Some(element) = document.get_element_by_id("loading_text") {
            match result {
                Ok(()) => element.remove(),
                Err(e) => {
                    element
                        .set_inner_html("<p>The app has crashed. See the developer console.</p>");
                    panic!("Failed to start eframe: {e:?}");
                }
            }
        }
    });
}
