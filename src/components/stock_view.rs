use crate::STOCK_INFO;
use dioxus::prelude::*;
use serde_json::{Map, Number, Value};
use std::env;

// fn get_api_key() -> String {
//     let vars = &mut env::vars();
//     vars.find(|var| var.0 == "API_KEY")
//         .unwrap_or((String::from("API_KEY"), String::from("")))
//         .1
// }

#[component]
pub fn StockView(symbol: Signal<(String, String)>) -> Element {
    let api_key = use_resource(|| async { get_finnhub_api_key().await });

    // let api_key = match api_key.read_unchecked().to_owned() {
    //     Some(res) => match res {
    //         Ok(s) => s,
    //         Err(e) => e.to_string(),
    //     },
    //     None => String::from("Error retrieving api key"),
    // };

    // println!("{}", api_key);
    //

    let mut stock = use_signal(|| Map::<String, Value>::new());
    // let mut quote = use_signal(|| Map::<String, Value>::new());
    let mut current_price = use_signal(|| String::from(""));
    let mut opening_price = use_signal(|| String::from(""));
    let mut previous_close = use_signal(|| String::from(""));
    let mut high = use_signal(|| String::from(""));
    let mut low = use_signal(|| String::from(""));
    let mut change = use_signal(|| String::from(""));
    let mut change_percent = use_signal(|| String::from(""));
    let mut metrics = use_signal(|| Value::Object(Map::<String, Value>::new()));

    let mut financials = use_signal(|| Map::<String, Value>::new());

    use_effect(move || {
        let _ = symbol();
        let api_key = api_key.read().clone();
        if let Some(Ok(key)) = api_key {
            let symbol = symbol().0.clone();
            // let stock = stock.clone();
            spawn(async move {
                if let Ok(data) = get_stock_quote(symbol.clone(), key.clone()).await {
                    stock.set(data);
                }
                if let Ok(data) = get_basic_financials(symbol.clone(), key).await {
                    financials.set(data);
                }
            });
        }
    });

    use_effect(move || {
        current_price.set(
            stock()
                .get("c")
                .unwrap_or(&Value::Number(Number::from_f64(0.0).unwrap()))
                .as_f64()
                .unwrap()
                .to_string(),
        );

        opening_price.set(
            stock()
                .get("o")
                .unwrap_or(&Value::Number(Number::from_f64(0.0).unwrap()))
                .as_f64()
                .unwrap()
                .to_string(),
        );

        previous_close.set(
            stock()
                .get("pc")
                .unwrap_or(&Value::Number(Number::from_f64(0.0).unwrap()))
                .as_f64()
                .unwrap()
                .to_string(),
        );

        high.set(
            stock()
                .get("h")
                .unwrap_or(&Value::Number(Number::from_f64(0.0).unwrap()))
                .as_f64()
                .unwrap()
                .to_string(),
        );

        low.set(
            stock()
                .get("l")
                .unwrap_or(&Value::Number(Number::from_f64(0.0).unwrap()))
                .as_f64()
                .unwrap()
                .to_string(),
        );

        change.set(
            stock()
                .get("d")
                .unwrap_or(&Value::Number(Number::from_f64(0.0).unwrap()))
                .as_f64()
                .unwrap_or(0.0)
                .to_string(),
        );

        change_percent.set(
            stock()
                .get("dp")
                .unwrap_or(&Value::Number(Number::from_f64(0.0).unwrap()))
                .as_f64()
                .unwrap_or(0.0)
                .to_string(),
        );

        metrics.set(
            financials()
                .get("metric")
                .unwrap_or(&Value::Object(Map::<String, Value>::new()))
                .to_owned(),
        );
    });

    rsx! {
             div {class:"w-[100%] h-[100%] flex flex-col p-[0.75rem] m-auto w-[100%] overflow-y-scroll relative",
                 div {position:"sticky",
                     h2 {class:"text-[#ffffff] text-center text-[1.5rem] font-bold",{format!("{}", symbol().1)}}
                     h3 {class:"text-[#ffffff] text-[1rem] text-center", {format!("{}", symbol().0)}}
                 }

             div {class:"grid grid-cols-[8fr_1fr] gap-x-[3rem] h-[100%] w-[100%]", visibility: if STOCK_INFO().get("symbol") == None {"hidden"} else {"visible"},
                 h3 {"Current Price"}
                 p {"${current_price}"}
                 h3 {"Previous Close"}
                 p {"${previous_close}"}
                 h3 {"Opening Price"}
                 p {"${opening_price}"}
                 h3 {"Change"}
                 p {"${change}"}
                 h3 {"Change Percent"}
                 p {"{change_percent}%"}
                 h3 {"High"}
                 p {"${high}"}
                 h3 {"Low"}
                 p {"${low}"}
                 for (k, v) in metrics().as_object().unwrap_or(&Map::<String, Value>::new()).into_iter() {
                     div {class:"flex flex-col justify-center items-start", h3 {{k.chars().fold(String::from(""), |a, e|
                         {
                             let len = &a.len();
                             if *len > 0  {
                                 let prev_c = a.chars().nth(len - 1).unwrap();
                                 if ((prev_c.is_alphabetic() && prev_c.is_lowercase()) || e.is_alphabetic() &&
                                     prev_c.is_digit(10))
                                 && e == e.to_ascii_uppercase()
                                 {a + " " + &e.to_string()}
                                 else { a + &e.to_string()}
                             }
                             else {
                                 a + e.to_ascii_uppercase().to_string().as_str()
                             }
                         }
                     )}}}
                     div {class:"flex flex-col justify-center items-start",
                         p {{  match v.to_owned() {
                             Value::Number(n) => n.to_string(),
                             Value::String(s) => s,
                             _ => String::new()
                         }}}
                    }}

             // p{"{financials:?}"}
             }
        }
    }
}

#[server]
async fn get_stock_quote(
    symbol: String,
    api_key: String,
) -> Result<Map<String, Value>, ServerFnError> {
    let body = reqwest::get(&format!(
        "https://finnhub.io/api/v1/quote?symbol={}&token={api_key}",
        symbol
    ))
    .await?
    .text()
    .await?;
    let quote: serde_json::Value = serde_json::from_str(&body)?;
    Ok(quote.as_object().unwrap().clone())
}

#[server]
async fn get_basic_financials(
    symbol: String,
    api_key: String,
) -> Result<Map<String, Value>, ServerFnError> {
    let body = reqwest::get(&format!(
        "https://finnhub.io/api/v1/stock/metric?symbol={}&metric=all&token={api_key}",
        symbol
    ))
    .await?
    .text()
    .await?;
    let financials: serde_json::Value = serde_json::from_str(&body)?;
    Ok(financials.as_object().unwrap().clone())
}

#[server]
async fn get_finnhub_api_key() -> Result<String, ServerFnError> {
    let key = match std::env::var("FINNHUB_API_KEY") {
        Ok(res) => res,
        Err(e) => e.to_string(),
    };

    Ok(key)
}
