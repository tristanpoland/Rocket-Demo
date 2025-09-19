use rocket::build;
use chrono::prelude::*;

#[macro_use] extern crate rocket;

#[get("/")]
fn index() -> &'static str {
    "Hello, world!"
}

#[get("/time")]
fn time() -> String {
    let local: DateTime<Local> = Local::now();
    format!("Current local time: {}", local.format("%Y-%m-%d %H:%M:%S"))
}

#[rocket::main]
async fn main() {
    build()
        .mount("/", routes![index, time])
        .launch()
        .await
        .unwrap();
}
