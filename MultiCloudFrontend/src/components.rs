use dioxus::prelude::*;
use crate::Product;

#[derive(Props, Clone, PartialEq)]
pub struct DashboardProps {
    pub products: Signal<Vec<Product>>,
    pub error_msg: Signal<Option<String>>,
    pub is_loading: Signal<bool>,
    pub title_filter: Signal<String>,
    pub min_price_filter: Signal<String>,
    pub max_price_filter: Signal<String>,
    pub sort_order: Signal<String>,
    pub on_search: EventHandler<()>,
}

#[component]
pub fn DashboardLayout(props: DashboardProps) -> Element {
    let mut title_filter = props.title_filter;
    let mut min_price_filter = props.min_price_filter;
    let mut max_price_filter = props.max_price_filter;
    let mut sort_order = props.sort_order;

    let clear_all_filters = move |_| {
        title_filter.set(String::new());
        min_price_filter.set(String::new());
        max_price_filter.set(String::new());
        sort_order.set(String::from("none"));
        props.on_search.call(());
    };

    rsx! {
        div { style: MD_SURFACE,

            // App Bar / Top Navigation
            header { style: MD_APP_BAR,
                h1 { style: MD_TITLE, "Multi Cloud Frontend" }
                p { style: MD_SUBTITLE, "Powered by Ruby 4.0 & Rails 8 API Engine" }
            }

            // --- Material 3 Filter Card Block ---
            div { style: MD_CARD,

                div { style: MD_FIELD,
                    label { style: MD_LABEL, "Search Title" }
                    input { 
                        r#type: "text", 
                        placeholder: "Filter items by name...", 
                        style: MD_INPUT,
                        value: "{title_filter}",
                        oninput: move |evt| title_filter.set(evt.value())
                    }
                }
                
                div { style: MD_ROW,
                    div { style: MD_FLEX_1,
                        label { style: MD_LABEL, "Min Price (₹)" }
                        input { 
                            r#type: "number", 
                            inputmode: "decimal",
                            placeholder: "99", 
                            style: MD_INPUT,
                            value: "{min_price_filter}",
                            oninput: move |evt| min_price_filter.set(evt.value())
                        }
                    }
                    
                    div { style: MD_FLEX_1,
                        label { style: MD_LABEL, "Max Price (₹)" }
                        input { 
                            r#type: "number", 
                            inputmode: "decimal",
                            placeholder: "999", 
                            style: MD_INPUT,
                            value: "{max_price_filter}",
                            oninput: move |evt| max_price_filter.set(evt.value())
                        }
                    }
                }

                div { style: MD_FIELD,
                    label { style: MD_LABEL, "Sort Arrangement" }
                    select { 
                        style: MD_SELECT,
                        value: "{sort_order}",
                        onchange: move |evt| sort_order.set(evt.value()),
                        option { value: "none", "Default Ordering" }
                        option { value: "asc", "Price: Lowest to Highest" }
                        option { value: "desc", "Price: Highest to Lowest" }
                    }
                }

                // Row action items layout grouping buttons cleanly side-by-side
                div { style: MD_ROW,
                    button { 
                        style: MD_OUTLINED_BUTTON,
                        onclick: clear_all_filters,
                        "Clear Filters"
                    }
                    button { 
                        style: MD_BUTTON,
                        onclick: move |_| props.on_search.call(()),
                        if (props.is_loading)() { "Loading..." } else { "Apply Filters" }
                    }
                }
            }

            // --- Material Error Banner ---
            if let Some(msg) = (props.error_msg)() {
                div { style: MD_ERROR_BANNER,
                    span { style: "font-weight: 700; margin-right: 8px;", "⚠️ Alert:" }
                    "{msg}"
                }
            }

            // --- Material Product Cards Matrix ---
            if (props.products)().is_empty() && !(props.is_loading)() {
                div { style: MD_FALLBACK, "No items match your criteria." }
            } else {
                div { style: MD_CARD_LIST,
                    for item in (props.products)().iter() {
                        div { key: "{item.id}", style: MD_PRODUCT_CARD,
                            div { style: MD_BADGE, "ID #{item.id}" }
                            h3 { style: MD_CARD_TITLE, "{item.title}" }
                            p { style: MD_CARD_PRICE, "₹{item.price:.2}" }
                        }
                    }
                }
            }
        }
    }
}

// =========================================================================
// Material Design 3 Design Tokens Dictionary 
// =========================================================================
const MD_SURFACE: &str = "max-width: 600px; margin: 0 auto; padding: 20px; font-family: Roboto, system-ui, sans-serif; background-color: #FEF7FF; min-height: 100vh; box-sizing: border-box; -webkit-tap-highlight-color: transparent;";
const MD_APP_BAR: &str = "margin-bottom: 24px; padding-bottom: 16px; border-bottom: 1px solid #E7E0EC; padding-top: 8px;";
const MD_TITLE: &str = "color: #1D1B20; font-size: 28px; font-weight: 700; margin: 0; letter-spacing: -0.5px;";
const MD_SUBTITLE: &str = "color: #49454F; font-size: 13px; margin: 6px 0 0 0; font-weight: 500;";
const MD_CARD: &str = "background-color: #F3EDF7; padding: 20px; border-radius: 16px; margin-bottom: 24px; display: flex; flex-direction: column; gap: 16px; box-shadow: 0px 1px 3px 1px rgba(0, 0, 0, 0.15), 0px 1px 2px 0px rgba(0, 0, 0, 0.30);";
const MD_FIELD: &str = "display: flex; flex-direction: column; gap: 6px;";
const MD_LABEL: &str = "font-weight: 700; font-size: 12px; color: #49454F; letter-spacing: 0.4px; text-transform: uppercase;";
const MD_INPUT: &str = "width: 100%; padding: 14px 16px; border: 1px solid #79747E; border-radius: 8px; box-sizing: border-box; font-size: 16px; background-color: #FFF; color: #1D1B20; transition: border-color 0.2s;";
const MD_SELECT: &str = "width: 100%; padding: 14px 16px; border: 1px solid #79747E; border-radius: 8px; background-color: #FFF; color: #1D1B20; font-size: 16px; box-sizing: border-box; height: 50px;";
const MD_BUTTON: &str = "flex: 2; padding: 14px; background-color: #6750A4; color: #FFF; border: none; border-radius: 100px; font-weight: 700; font-size: 16px; cursor: pointer; min-height: 48px; box-shadow: 0px 1px 2px rgba(0, 0, 0, 0.3); transition: background-color 0.2s;";
const MD_OUTLINED_BUTTON: &str = "flex: 1; padding: 14px; background-color: transparent; color: #6750A4; border: 1px solid #79747E; border-radius: 100px; font-weight: 700; font-size: 16px; cursor: pointer; min-height: 48px; text-align: center; box-sizing: border-box;";
const MD_ERROR_BANNER: &str = "padding: 14px 16px; background-color: #F2B8B5; color: #601410; border-radius: 12px; margin-bottom: 24px; font-size: 14px; font-weight: 500;";
const MD_FALLBACK: &str = "text-align: center; padding: 48px 24px; color: #49454F; border: 2px dashed #938F99; border-radius: 16px; font-size: 15px; font-weight: 500;";
const MD_CARD_LIST: &str = "display: flex; flex-direction: column; gap: 14px;";
const MD_PRODUCT_CARD: &str = "border: 1px solid #CAC4D0; border-radius: 12px; padding: 18px; background-color: #FFF; display: flex; flex-direction: column; gap: 6px; box-shadow: 0px 1px 2px rgba(0, 0, 0, 0.05);";
const MD_BADGE: &str = "display: inline-block; font-size: 11px; font-weight: 700; padding: 4px 10px; background-color: #E8DEF8; border-radius: 8px; color: #1D192B; align-self: flex-start;";
const MD_CARD_TITLE: &str = "margin: 4px 0; color: #1D1B20; font-size: 18px; font-weight: 700;";
const MD_CARD_PRICE: &str = "margin: 0; color: #6750A4; font-size: 22px; font-weight: 800;";
const MD_ROW: &str = "display: flex; gap: 14px; width: 100%; align-items: center;";
const MD_FLEX_1: &str = "flex: 1; display: flex; flex-direction: column; gap: 6px;";