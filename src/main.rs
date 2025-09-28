use std::env;
mod models;
mod schema;
use slint::*;
use diesel::prelude::*;
use dotenv::dotenv;
slint::include_modules!();

fn main() -> Result<(), slint::PlatformError> {
    let connection = init_db();
    let main_window = MainWindow::new()?;
    let ui_weak = main_window.as_weak();
    main_window.on_login_request(move |user| {
        println!("hash = {}, name = {}", user.hash, user.name);
        if user.name == "admin" && user.hash == "admin" {
            if let Some(ui) = ui_weak.upgrade() {
                ui.set_is_login(true);
            }
        }
    });
    main_window.run()?;
    Ok(())
}

fn init_db() -> PgConnection {
    dotenv().ok();
    
    let database_url = std::format!(
    "postgres://{}:{}@{}:{}/{}",
    std::env::var("DB_USER").unwrap_or_else(|_| "postgres".to_string()),
    std::env::var("DB_PASSWD").unwrap_or_else(|_| "password".to_string()),
    std::env::var("DB_SERVER").unwrap_or_else(|_| "localhost".to_string()),
    std::env::var("DB_PORT").unwrap_or_else(|_| "5432".to_string()),
    std::env::var("DB_NAME").unwrap_or_else(|_| "tajacara".to_string())
);

    PgConnection::establish(&database_url)
        .unwrap_or_else(|_| panic!("Error connecting to {}", database_url))
}

