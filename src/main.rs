use sqlx::{self, Sqlite, SqlitePool};
use tokio;

#[tokio::main]
async fn main() -> Result<(), sqlx::Error> {
    let url = "sqlie:storage_manager.db";
    let pool = setup_db(url).await?;
    todo!()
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
const ADD_LOCATION: &'static str = "INSERT INTO locations (name) VALUES (?)";
const INSERT_BOX: &'static str = "INSERT INTO boxes (location_id, number, name) VALUES (?, ?, ?)";
const INSERT_ITEM: &'static str = "INSERT INTO items (box_id, name, categories) VALUES (?, ?, ?)";
const SELECT_ALL_ITEMS_IN_BOX: &'static str = "SELECT name FROM items WHERE box_id = ?";


type BoxNumber = i32;
type ItemName<'a> = &'a str;
type BoxName<'a> = &'a str;
type LocationName<'a> = &'a str;
type Category<'a> = &'a str;
trait SqlLiteWrapper<'a>{
    async fn add_location(&self, location_name: LocationName<'a>) -> Result<(),sqlx::Error>;
    async fn insert_box(&self, location_name: LocationName<'a>, box_number: BoxNumber, box_name: Option<BoxName<'a>>) -> Result<(),sqlx::Error>;
    async fn insert_item(&self, box_number: BoxNumber, iten_name: ItemName<'a>, categories: Vec<Category<'a>>) -> Result<(),sqlx::Error>;
    async fn move_box(&self, box_number: BoxNumber, new_location: LocationName<'a> ) -> Result<(),sqlx::Error>;
    async fn move_item(&self, old_box: BoxNumber, new_box: BoxNumber) -> Result<(),sqlx::Error>;
    async fn find_item(&self, item_name: ItemName<'a>) -> Result<Vec<BoxNumber>, sqlx::Error>;
    async fn list_items_in_box(&self, box_number: BoxNumber) -> Result<Vec<String>, sqlx::Error>;
    async fn list_items_in_location(&self, location_name: LocationName<'a>)-> Result<Vec<(BoxNumber, Vec<ItemName<'a>>)>, sqlx::Error>;
} 

impl<'a> SqlLiteWrapper<'a> for sqlx::Pool<Sqlite>{
    async fn add_location(&self, location_name: LocationName<'a>) -> Result<(),sqlx::Error> {
        sqlx::query(ADD_LOCATION)
            .bind(location_name)
            .execute(self)
            .await?;
        Ok(())
    }

    async fn insert_box(&self, location_name: LocationName<'a>, box_number: BoxNumber, box_name: Option<BoxName<'a>>) -> Result<(),sqlx::Error> {
        
        let (location_id,): (i32,) = sqlx::query_as::<_, (i32,)>("SELECT id FROM locations WHERE name = ?")
            .bind(location_name)
            .fetch_one(self).await?;
    
        let name = box_name.unwrap_or("None");
        sqlx::query(INSERT_BOX)
            .bind(location_id)
            .bind(box_number)
            .bind(name)
            .execute(self)
            .await?;

        Ok(())
    }

    async fn insert_item(&self, box_number: BoxNumber, iten_name: ItemName<'a>, categories: Vec<Category<'a>>) -> Result<(),sqlx::Error> {

        let (box_id,): (i32,) = sqlx::query_as::<_, (i32,)>("SELECT id FROM boxes WHERE number = ?")
            .bind(box_number)
            .fetch_one(self).await?;

        sqlx::query(INSERT_ITEM)
            .bind(box_id)
            .bind(iten_name)
            .bind(categories.join(","))
            .execute(self)
            .await?;
        Ok(())
    }

    async fn move_box(&self, box_number: BoxNumber, new_location: LocationName<'a> ) -> Result<(),sqlx::Error> {
        todo!()
    }

    async fn move_item(&self, old_box: BoxNumber, new_box: BoxNumber) -> Result<(),sqlx::Error> {
        todo!()
    }

    async fn find_item(&self, item_name: ItemName<'a>) -> Result<Vec<BoxNumber>, sqlx::Error> {
        todo!()
    }

    async fn list_items_in_box(&self, box_number: BoxNumber) -> Result<Vec<String>, sqlx::Error> {
        let (box_id,): (i32,) = sqlx::query_as::<_, (i32,)>("SELECT id FROM boxes WHERE number = ?")
            .bind(box_number)
            .fetch_one(self).await?;

        let items: Vec<(String,)> = sqlx::query_as(SELECT_ALL_ITEMS_IN_BOX)
            .bind(box_id)
            .fetch_all(self)
            .await?;

        Ok(items.into_iter().map(|tuple| tuple.0).collect())
    }

    async fn list_items_in_location(&self, location_name: LocationName<'a>)-> Result<Vec<(BoxNumber, Vec<ItemName<'a>>)>, sqlx::Error> {
        todo!()
    }
}

#[cfg(test)]
pub mod data_tests{
    use super::*;

    #[tokio::test]
    async fn test_insert_and_query(){
        let pool = setup_db("sqlite::memory:").await.unwrap();
        let location_name = "Garage";
        let item_name = "Hammer";
        let item_categories = vec!["tools","metal"];
        let box_number = 1;

        // Insert location
        pool.add_location(location_name).await.unwrap();

        // Insert box
        pool.insert_box(location_name, box_number, None).await.unwrap();

        // Insert item
        pool.insert_item(box_number,item_name,item_categories).await.unwrap();

        // Query: Find all items in box "Toolbox"
        let items = pool.list_items_in_box(box_number).await.unwrap();

        assert_eq!(items[0], "Hammer");
    }
}