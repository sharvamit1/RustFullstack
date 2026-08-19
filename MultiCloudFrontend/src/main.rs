use dioxus::prelude::*;
use serde::Deserialize;

mod components;
use components::DashboardLayout;

pub const FAVICON: Asset = asset!("/assets/favicon.ico");
pub const MAIN_CSS: Asset = asset!("/assets/main.css");

pub const LOCAL_HOST_URL: &str = "http://localhost:9001";

#[derive(Deserialize, Clone, PartialEq, Debug)]
pub struct Product {
    pub id: u32,
    pub title: String,
    pub price: f64,
}

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    let mut products = use_signal(Vec::<Product>::new);
    let mut error_msg = use_signal(|| Option::<String>::None);
    let mut is_loading = use_signal(|| false);

    let title_filter = use_signal(String::new);
    let min_price_filter = use_signal(String::new);
    let max_price_filter = use_signal(String::new);
    let sort_order = use_signal(|| String::from("none"));

    let fetch_data = move |_| {
        spawn(async move {
            is_loading.set(true);
            error_msg.set(None);

            let mut query_string = String::from("?");
            if !title_filter.read().is_empty() { query_string.push_str(&format!("title={}&", title_filter.read())); }
            if !min_price_filter.read().is_empty() { query_string.push_str(&format!("min_price={}&", min_price_filter.read())); }
            if !max_price_filter.read().is_empty() { query_string.push_str(&format!("max_price={}&", max_price_filter.read())); }
            if sort_order.read().as_str() != "none" { query_string.push_str(&format!("sort={}&", sort_order.read())); }

            let url = format!("{}/products{}", LOCAL_HOST_URL, query_string);

            // WASM Web
            #[cfg(target_arch = "wasm32")]
            {
                match gloo_net::http::Request::get(&url).send().await {
                    Ok(response) => {
                        if response.ok() {
                            match response.json::<Vec<Product>>().await {
                                Ok(data) => products.set(data),
                                Err(_) => error_msg.set(Some("Failed to parse response payload syntax".to_string())),
                            }
                        } else {
                            error_msg.set(Some(format!("Server returned error code: {}", response.status())));
                        }
                    }
                    Err(err) => error_msg.set(Some(format!("Local backend server connection failed: {}", err))),
                }
            }

            // Desktop [Windows]
            #[cfg(not(target_arch = "wasm32"))]
            {
                let url_clone = url.clone();
                let thread_result = tokio::task::spawn_blocking(move || {
                    ureq::get(&url_clone).call()
                }).await;

                match thread_result {
                    Ok(Ok(response)) => {
                        match response.into_json::<Vec<Product>>() {
                            Ok(data) => products.set(data),
                            Err(_) => error_msg.set(Some("Failed to parse desktop response syntax".to_string())),
                        }
                    }
                    Ok(Err(ureq::Error::Status(code, _))) => {
                        error_msg.set(Some(format!("Server returned error status code: {}", code)));
                    }
                    Ok(Err(err)) => {
                        error_msg.set(Some(format!("Desktop network pipe connection dropped: {}", err)));
                    }
                    Err(_) => {
                        error_msg.set(Some("Internal async worker thread breakdown".to_string()));
                    }
                }
            }

            is_loading.set(false);
        });
    };

    use_effect(move || {
        fetch_data(());
    });

    rsx! {
        document::Link { rel: "icon", href: FAVICON }
        document::Link { rel: "stylesheet", href: MAIN_CSS }

        DashboardLayout {
            products,
            error_msg,
            is_loading,
            title_filter,
            min_price_filter,
            max_price_filter,
            sort_order,
            on_search: fetch_data
        }
    }
}