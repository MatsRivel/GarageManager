mod db_wrapper;
mod sql_lite_wrapper;
use db_wrapper::*;
use sql_lite_wrapper::*;

use std::{net::SocketAddr, sync::Arc, time::Duration};
use sqlx::{self, Pool, Sqlite, SqlitePool};
use tokio::{self, time::sleep};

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
async fn get_box_contents(Path(box_number): Path<i32>, pool: Arc<Pool<Sqlite>>) -> String {
    pool
        .list_items_in_box(box_number)
        .await
        .unwrap_or(vec![format!("Box {box_number} not found")])
        .join("\n")

}
async fn get_location_contents(Path(location_name): Path<String>, pool: Arc<Pool<Sqlite>>) -> String {
    pool
        .list_items_in_location(&location_name)
        .await
        .unwrap()
        .into_iter()
        .flat_map(|(number,vec)| 
            vec.into_iter().map(move |s| format!("{s} <-- Box({number})\n")))
        .collect()
}
async fn insert_item(Path((location_name,box_number,item_name)): Path<(String,i32,String)>, pool: Arc<Pool<Sqlite>>){
    println!("insert_item({location_name}, {box_number}, {item_name})");
    if let Ok(location_exists) = dbg!(pool.location_exists(&location_name).await){
        if !location_exists{
            pool.add_location(&location_name).await.unwrap();
        }
        if let Ok(box_exists) = dbg!(pool.box_exists(box_number).await){
            if !box_exists{
                pool.insert_box(&location_name, box_number, None).await.unwrap();
            }
            pool.insert_item(box_number, &item_name, &vec![]).await.unwrap();
        }else{
            panic!("No box {box_number} in location {location_name}");
        }
    }else{
            panic!("No location {location_name}");
    }
}

async fn get_location_row(Path(location_name): Path<String>, pool: Arc<Pool<Sqlite>>)->String{
    let location_id = match pool.get_location_id(&location_name).await{
        Ok(v) => v,
        Err(e) => return e.to_string(),
    };
    pool.get_location_row(location_id).await.map_or("None".to_string(), |v| format!("{v:#?}"))
}
async fn get_box_row(Path(box_number): Path<i32>, pool: Arc<Pool<Sqlite>>)->String{
    let box_id = match pool.get_box_id(box_number).await{
        Ok(v) => v,
        Err(e) => return e.to_string(),
    };
    pool.get_box_row(box_id).await.map_or("None".to_string(), |v| format!("{v:#?}"))
}
async fn get_item_row(Path((box_number, item_name)): Path<(i32,String)>, pool: Arc<Pool<Sqlite>>)->String{
    let item_id = match pool.get_item_id(box_number, &item_name).await{
        Ok(v) => v,
        Err(e) => return e.to_string(),
    };
    pool.get_item_row(item_id).await.map_or("None".to_string(), |v| format!("{v:#?}"))
}
#[tokio::main]
async fn main() -> Result<(), sqlx::Error> {
    // let url = "sqlite://storage_manager.db";
    let url = "sqlite::memory:";
    let pool = setup_db(url).await?;
    let shared_pool = Arc::new(pool);
    
    let app = Router::new()
    .route(
        "/location/{location_id}",
        get({
            let pool = shared_pool.clone();
            move |path| get_location_row(path, pool)
        }),
    )
    .route(
        "/box/{box_id}",
        get({
            let pool = shared_pool.clone();
            move |path| get_box_row(path, pool)
        }),
    )
    .route(
        "/box/{box_id}/{item_id}",
        get({
            let pool = shared_pool.clone();
            move |path| get_item_row(path, pool)
        }),
    )
    .route(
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
    ).route(
        "/box-contents/{box_number}",
        get({
            let pool = shared_pool.clone();
            move |path| get_box_contents(path, pool)
        }),
    ).route(
        "/location-contents/{location_name}",
        get({
            let pool = shared_pool.clone();
            move |path| get_location_contents(path, pool)
        }),
    ).route(
        "/insert_item/{location_name}/{box_number}/{item_name}",
        get({
            let pool = shared_pool.clone();
            move |path| insert_item(path, pool)
        }),
    );

    let addr = SocketAddr::from(([127, 0, 0, 1], 3000));
    let server_url = format!("http://{}:{}",dbg!(addr.ip()), dbg!(addr.port()));

    let handle = tokio::spawn(async move {
        sleep(Duration::from_secs(3)).await;
        let location_name = "Room_64";
        let box_number = 30;
        let item_name = "Screw";
        println!("Trying to insert Location({location_name}) <-- Box({box_number}) <-- Item({item_name})");
        reqwest::get(dbg!(format!("{server_url}/insert_item/{location_name}/{box_number}/{item_name}"))).await

    });
    println!("Server running at http://{}", addr);

    axum::serve(tokio::net::TcpListener::bind(addr).await?, app.into_make_service()).await?;
    let _ = handle.await;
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

