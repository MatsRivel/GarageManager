use sqlx::{Pool, Sqlite};

use crate::{setup_db, sql_lite_wrapper::{BoxNumber, Category, ItemName, LocationName, SqlLiteWrapper}};


pub struct DbWrapper{
    pool: Pool<Sqlite>

}impl DbWrapper{
    pub async fn new_local()->Self{
        let pool = setup_db("sqlite::memory:").await.unwrap();
        Self{pool}
    }
    pub async fn add<'a>(&'a self, location_name: LocationName<'a>, box_number: Option<BoxNumber>, item_name: Option<ItemName<'a>>, categories: Option<&'a Vec<Category<'a>>>)->Result<(),sqlx::Error>{
        if !self.pool.location_exists(location_name).await?{
            self.pool.add_location(location_name).await?;
        }
        if let Some(box_number) = box_number{
            if !self.pool.box_exists_in_location(location_name, box_number).await?{
                self.pool.insert_box(location_name, box_number, None).await?;
            }
            if let Some(item_name) = item_name && let Some(categories) = categories{
                self.pool.insert_item(box_number, item_name, categories).await?;
            }
        }
        Ok(())
    }
    pub async fn move_box<'a>(&'a self, box_number: BoxNumber, new_location_name: LocationName<'a>)->Result<(),sqlx::Error>{
        self.pool.move_box(box_number, new_location_name).await
    }
    pub async fn move_item<'a>(&'a self, item_name: ItemName<'a>, from_box: BoxNumber, to_box: BoxNumber)->Result<(),sqlx::Error>{
        self.pool.move_item(item_name, from_box, to_box).await
    }
    pub async fn find_item(&'_ self, item_name: ItemName<'_>)-> Result<Vec<(String, BoxNumber)>,sqlx::Error>{
        let box_numbers = self.pool.find_item(item_name).await?;
        let mut output = Vec::with_capacity(box_numbers.len());
        for box_number in box_numbers.into_iter(){
            let location_name = self.pool.find_box(box_number).await?;
            output.push((location_name,box_number));

        }
        Ok(output)
    }
}

#[cfg(test)]
pub mod db_wrapper_test{
    use super::*;
    #[tokio::test]
    async fn test_add(){
        let db = DbWrapper::new_local().await;
        db.add("Garage", Some(3), Some("Hammer"), Some(&vec!["Tool", "Metal"])).await.unwrap();
    }
}
