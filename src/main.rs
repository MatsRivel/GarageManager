mod db_wrapper;
mod sql_lite_wrapper;
use db_wrapper::*;
use sql_lite_wrapper::*;

use std::{net::SocketAddr, sync::Arc};
use sqlx::{self, Pool, Sqlite, SqlitePool};
use tokio;

use axum::{
    extract::Path,
    response::Json,
    routing::get,
    Router,
};



async fn get_box_location(Path(box_number): Path<i32>, pool: Arc<Pool<Sqlite>>) -> String {
    // Replace with your actual query logic
    pool.find_box(box_number).await.unwrap_or(format!("Box_number '{box_number}' not found."))
}
async fn get_item_location(Path(item_name): Path<String>, pool: Arc<Pool<Sqlite>>) -> String {
    if let Ok(boxes) = pool.find_item(&item_name).await{
        let mut output = Vec::with_capacity(boxes.len());
        for box_number in boxes.into_iter(){
            let box_location = pool.find_box(box_number).await.unwrap();
            output.push(format!("{box_location}({box_number})"));
        }
        output.join("\n")
    }else{
        format!("Item name '{item_name}' not found")
    }
}

#[tokio::main]
async fn main() -> Result<(), sqlx::Error> {
    let url = "sqlite://storage_manager.db";
    let pool = setup_db(url).await?;
    let shared_pool = Arc::new(pool);
    
    let app = Router::new().route(
        "/box-location/{box_number}",
        get({
            let pool = shared_pool.clone();
            move |path| get_box_location(path, pool)
        }),
    ).route(
        "/item-location/{iten_name}",
        get({
            let pool = shared_pool.clone();
            move |path| get_item_location(path, pool)
        }),
    );


    let addr = SocketAddr::from(([127, 0, 0, 1], 3000));
    println!("Server running at http://{}", addr);

    axum::serve(tokio::net::TcpListener::bind(addr).await?, app.into_make_service()).await?;

    Ok(())

}

async fn setup_db(url:&str)-> Result<SqlitePool,sqlx::Error>{
    let pool = SqlitePool::connect(url).await?;
    create_tables(&pool).await?;
    Ok(pool)
}
async fn create_tables(pool: &sqlx::SqlitePool) -> Result<(), sqlx::Error> {
    // Create locations table
    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS locations (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            name TEXT NOT NULL UNIQUE
        );
        "#
    )
    .execute(pool)
    .await?;

    // Create boxes table
    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS boxes (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            location_id INTEGER NOT NULL,
            number INTEGER NOT NULL,
            name TEXT,
            FOREIGN KEY(location_id) REFERENCES locations(id)
        );
        "#
    )
    .execute(pool)
    .await?;

    // Create items table
    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS items (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            box_id INTEGER NOT NULL,
            name TEXT NOT NULL,
            categories TEXT,
            FOREIGN KEY(box_id) REFERENCES boxes(id)
        );
        "#
    )
    .execute(pool)
    .await?;

    Ok(())
}

