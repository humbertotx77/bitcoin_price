use serde::Deserialize;
use reqwest::Error;

#[derive(Deserialize)]
struct ApiResponse {
    bitcoin: BitcoinData,
}

#[derive(Deserialize)]
struct BitcoinData {
    usd: f64,
}

#[tokio::main]
async fn main() -> Result<(), Error> {
    let url = "https://api.coingecko.com/api/v3/simple/price?ids=bitcoin&vs_currencies=usd";
    let response = reqwest::get(url).await?;
    let api_response: ApiResponse = response.json().await?;

    println!("El precio actual de Bitcoin es: ${}", api_response.bitcoin.usd);

    Ok(())
}