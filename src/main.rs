mod models;
mod repositories;
mod schema;

#[rocket::main]
async fn main() {
    let _ = rocket::build()
        .mount("/", rocket::routes![get_rustaceans])
        .launch()
        .await;
}

#[rocket::get("/rustaceans")]
fn get_rustaceans() {}
