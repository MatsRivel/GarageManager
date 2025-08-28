use sqlx::{self, Pool, Sqlite};
pub type BoxNumber = i32;
pub type ItemName<'a> = &'a str;
pub type BoxName<'a> = &'a str;
pub type LocationName<'a> = &'a str;
pub type Category<'a> = &'a str;

const INSERT_LOCATION: &'static str = "INSERT INTO locations (name) VALUES (?)";
const INSERT_BOX: &'static str = "INSERT INTO boxes (location_id, number, name) VALUES (?, ?, ?)";
const INSERT_ITEM: &'static str = "INSERT INTO items (box_id, name, categories) VALUES (?, ?, ?)";

const GET_LOCATION_ID: &'static str = "SELECT id FROM locations WHERE name = ?";
const GET_BOX_ID: &'static str = "SELECT id FROM boxes WHERE number = ?";
const GET_ITEM_ID: &'static str = "SELECT id FROM items WHERE box_id = ? AND name = ?";

const GET_LOCATION_NAME: &'static str = "SELECT name FROM locations WHERE id = ?";
const GET_BOX_NUMBER: &'static str = "SELECT number FROM boxes WHERE id = ?";

const MOVE_ITEM: &'static str = "UPDATE items SET box_id = ? WHERE id = ?";
const MOVE_BOX: &'static str = "UPDATE boxes SET location_id = ? WHERE id = ?";
const SELECT_ALL_BOXES_IN_LOCATION: &'static str = "SELECT number FROM boxes WHERE location_id = ?";
const SELECT_ALL_ITEMS_IN_BOX: &'static str = "SELECT name FROM items WHERE box_id = ?";
const SELECT_ALL_LOCATIONS: &'static str = "SELECT name FROM locations";
const FIND_ITEM_BOXES: &'static str = "SELECT box_id FROM items WHERE name = ?";

const FIND_BOX_LOCATION: &'static str = "SELECT location_id FROM boxes WHERE number = ?";

const GET_LOCATION_ROW: &'static str = "SELECT * FROM locations WHERE id = ?";
const GET_BOX_ROW: &'static str = "SELECT * FROM boxes WHERE id = ?";
const GET_ITEM_ROW: &'static str = "SELECT * FROM items WHERE id = ?";

#[derive(sqlx::FromRow, Debug)]
pub struct LocationRow{
    id: i32,
    name: String
}

#[derive(sqlx::FromRow, Debug)]
pub struct BoxRow{
    id: i32,
    location_id: i32,
    number: i32,
    name: Option<String>
}

#[derive(sqlx::FromRow, Debug)]
pub struct ItemRow{
    id: i32,
    box_id: i32,
    name: String,
    categories: String

}
pub trait SqlLiteWrapper<'a>{
    async fn get_location_row(&self, location_id: i32)->Option<LocationRow>;
    async fn get_box_row(&self, box_id: i32)->Option<BoxRow>;
    async fn get_item_row(&self, item_id: i32)->Option<ItemRow>;
    async fn add_location(&self, location_name: LocationName<'a>) -> Result<(),sqlx::Error>;
    
    async fn get_item_id(&self, box_number: BoxNumber, item_name: ItemName<'a>)-> Result<i32, sqlx::Error>;
    async fn get_box_id(&self, box_number: BoxNumber)-> Result<i32, sqlx::Error>;
    async fn get_box_number(&self, box_id: i32)-> Result<BoxNumber, sqlx::Error>;
    async fn get_location_id(&self, location_name: LocationName<'a>)-> Result<i32, sqlx::Error>;
    
    async fn insert_box(&self, location_name: LocationName<'a>, box_number: BoxNumber, box_name: Option<BoxName<'a>>) -> Result<(),sqlx::Error>;
    async fn insert_item(&self, box_number: BoxNumber, iten_name: ItemName<'a>, categories: &'a Vec<Category<'a>>) -> Result<(),sqlx::Error>;
    
    async fn move_box(&self, box_number: BoxNumber, new_location: LocationName<'a> ) -> Result<(),sqlx::Error>;
    async fn move_item(&self, item_name: ItemName<'a>, from_box: BoxNumber, to_box: BoxNumber) -> Result<(),sqlx::Error>;
    
    async fn find_box(&self, box_number: BoxNumber) -> Result<String, sqlx::Error>;
    async fn find_item(&self, item_name: ItemName<'a>) -> Result<Vec<BoxNumber>, sqlx::Error>;
    
    async fn list_items_in_box(&self, box_number: BoxNumber) -> Result<Vec<String>, sqlx::Error>;
    async fn list_boxes_in_location(&self, location_name: LocationName<'a>)-> Result<Vec<BoxNumber>, sqlx::Error>;
    async fn list_items_in_location(&self, location_name: LocationName<'a>)-> Result<Vec<(BoxNumber, Vec<String>)>, sqlx::Error>;
    async fn list_locations(&self)-> Result<Vec<String>, sqlx::Error>;
    
    async fn location_exists(&self, location_name: LocationName<'a>)->Result<bool,sqlx::Error> ;
    async fn box_exists(&self, box_number: BoxNumber) -> Result<bool,sqlx::Error> ;
    async fn box_exists_in_location(&self, location_name: LocationName<'a>, box_number: BoxNumber) -> Result<bool,sqlx::Error> ;
    async fn item_exists_in_box(&self, box_number: BoxNumber, item_name: ItemName<'a>) -> Result<bool,sqlx::Error>;

    async fn get_location_name(&self, location_id: i32)->Result<String,sqlx::Error>;

} 


impl<'a> SqlLiteWrapper<'a> for Pool<Sqlite>{
    async fn add_location(&self, location_name: LocationName<'a>) -> Result<(),sqlx::Error> {
        sqlx::query(INSERT_LOCATION)
            .bind(location_name)
            .execute(self)
            .await?;
        Ok(())
    }

    async fn insert_box(&self, location_name: LocationName<'a>, box_number: BoxNumber, box_name: Option<BoxName<'a>>) -> Result<(),sqlx::Error> {
        let location_id = self.get_location_id(location_name).await?;
    
        sqlx::query(INSERT_BOX)
            .bind(location_id)
            .bind(box_number)
            .bind(box_name.unwrap_or("None"))
            .execute(self)
            .await?;
        
        Ok(())
    }

    async fn insert_item(&self, box_number: BoxNumber, iten_name: ItemName<'a>, categories: &'a Vec<Category<'a>>) -> Result<(),sqlx::Error> {
        let box_id = self.get_box_id(box_number).await?;
    
        sqlx::query(INSERT_ITEM)
            .bind(box_id)
            .bind(iten_name)
            .bind(categories.join(","))
            .execute(self)
            .await?;
        Ok(())
    }

    async fn move_box(&self, box_number: BoxNumber, new_location: LocationName<'a> ) -> Result<(),sqlx::Error> {
        let box_id = self.get_box_id(box_number).await?;
        let location_id = self.get_location_id(new_location).await?;

        sqlx::query(MOVE_BOX)
            .bind(location_id)
            .bind(box_id)
            .execute(self)
            .await?;
        Ok(())
    }

    async fn move_item(&self, item_name: ItemName<'a>, from_box: BoxNumber, to_box: BoxNumber) -> Result<(),sqlx::Error> {
        let to_box_id = self.get_box_id(to_box).await?;
        let item_id = self.get_item_id(from_box, item_name).await?;
        sqlx::query(MOVE_ITEM)
            .bind(to_box_id)
            .bind(item_id)
            .execute(self)
            .await?;
        
        Ok(())
    }

    async fn find_item(&self, item_name: ItemName<'a>) -> Result<Vec<BoxNumber>, sqlx::Error> {
        let box_ids: Vec<(i32,)> = sqlx::query_as(FIND_ITEM_BOXES)
            .bind(item_name)
            .fetch_all(self)
            .await?;
        let mut box_numbers = Vec::with_capacity(box_ids.len());
        for (box_id,) in box_ids{
            box_numbers.push(self.get_box_number(box_id).await?);
        }
        Ok(box_numbers)
    }

    async fn list_items_in_box(&self, box_number: BoxNumber) -> Result<Vec<String>, sqlx::Error> {
        let box_id =  self.get_box_id(box_number).await?;

        let items: Vec<(String,)> = sqlx::query_as(SELECT_ALL_ITEMS_IN_BOX)
            .bind(box_id)
            .fetch_all(self)
            .await?;

        Ok(items.into_iter().map(|tuple| tuple.0).collect())
    }

    async fn list_items_in_location(&self, location_name: LocationName<'a>)-> Result<Vec<(BoxNumber, Vec<String>)>, sqlx::Error> {
        let boxes = self.list_boxes_in_location(location_name).await?;
        let mut output = vec![];
        for box_number in boxes.into_iter(){
            let box_contents = self.list_items_in_box(box_number).await?;
            output.push((box_number,box_contents));
        }
        Ok(output)
    }
    
    async fn get_box_id(&self, box_number: BoxNumber) -> Result<i32, sqlx::Error>  {
        let (box_id,): (i32,) = sqlx::query_as::<_, (i32,)>(GET_BOX_ID)
            .bind(box_number)
            .fetch_one(self).await?;
        Ok(box_id)
    }
    
    async fn get_location_id(&self, location_name: LocationName<'a>)-> Result<i32, sqlx::Error> {
        let (location_id,): (i32,) = sqlx::query_as::<_, (i32,)>(GET_LOCATION_ID)
            .bind(location_name)
            .fetch_one(self).await?;
        Ok(location_id)
    }
    
    async fn get_item_id(&self, box_number: BoxNumber, item_name: ItemName<'a>)-> Result<i32, sqlx::Error> {
        let box_id = self.get_box_id(box_number).await?;
        let (item_id,): (i32,) = sqlx::query_as::<_, (i32,)>(GET_ITEM_ID)
            .bind(box_id)
            .bind(item_name)
            .fetch_one(self)
            .await?;
        Ok(item_id)
    }
    async fn get_box_number(&self, box_id: i32)-> Result<BoxNumber, sqlx::Error> {
        // let (box_number,): (i32,) = sqlx::query_as::<_, (i32,)>(GET_BOX_NUMBER)
        //     .bind(box_id)
        //     .fetch_one(self).await?;
        let container = self.get_box_row(box_id).await.ok_or(sqlx::Error::RowNotFound)?;
        Ok(container.number)
    }
    
    async fn list_boxes_in_location(&self, location_name: LocationName<'a>)-> Result<Vec<BoxNumber>, sqlx::Error> {
        let location_id = self.get_location_id(location_name).await?;
        let items: Vec<(i32,)> = sqlx::query_as(SELECT_ALL_BOXES_IN_LOCATION)
            .bind(location_id)
            .fetch_all(self)
            .await?;

        Ok(items.into_iter().map(|tuple| tuple.0).collect())
    }
    
    async fn list_locations(&self)-> Result<Vec<String>, sqlx::Error> {
        let output = sqlx::query_as::<_, (String,)>(SELECT_ALL_LOCATIONS)
            .fetch_all(self)
            .await?
            .into_iter()
            .map(|(s,)|s )
            .collect();
        Ok(output)
    }
    
    async fn location_exists(&self, location_name: LocationName<'a>) -> Result<bool,sqlx::Error> {
        let exists: bool = sqlx::query_scalar(
                "SELECT EXISTS(SELECT 1 FROM locations WHERE name = ?)"
            )
            .bind(location_name)
            .fetch_one(self)
            .await?;
        Ok(exists)
    }
    
    async fn box_exists(&self, box_number: BoxNumber) -> Result<bool,sqlx::Error>  {
        let exists: bool = sqlx::query_scalar(
                "SELECT EXISTS(SELECT 1 FROM boxes WHERE number = ?)"
            )
            .bind(box_number)
            .fetch_one(self)
            .await?;
        Ok(exists)
    }
    
    async fn box_exists_in_location(&self, location_name: LocationName<'a>, box_number: BoxNumber) -> Result<bool,sqlx::Error>  {
        let location_id = self.get_location_id(location_name).await?;
        let exists: bool = sqlx::query_scalar(
                "SELECT EXISTS(SELECT 1 FROM boxes WHERE number = ? AND location_id = ?)"
            )
            .bind(box_number)
            .bind(location_id)
            .fetch_one(self)
            .await?;
        Ok(exists)
    }
    
    async fn item_exists_in_box(&self, box_number: BoxNumber, item_name: ItemName<'a>) -> Result<bool,sqlx::Error>  {
        let box_id = self.get_box_id(box_number).await?;
        let exists: bool = sqlx::query_scalar(
                "SELECT EXISTS(SELECT 1 FROM items WHERE name = ? AND box_id = ?)"
            )
            .bind(item_name)
            .bind(box_id)
            .fetch_one(self)
            .await?;
        Ok(exists)
    }
    
    async fn find_box(&self, box_number: BoxNumber) -> Result<String, sqlx::Error> {
        let (location_id,): (i32,) = sqlx::query_as(FIND_BOX_LOCATION)
            .bind(box_number)
            .fetch_one(self)
            .await?;
        let location_name = self.get_location_name(location_id).await?;
        Ok(location_name)
    }
    
    async fn get_location_name(&self, location_id: i32)->Result<String,sqlx::Error> {
        let (name,): (String,) = sqlx::query_as::<_, (String,)>(GET_LOCATION_NAME)
            .bind(location_id)
            .fetch_one(self)
            .await?;

        Ok(name)
    }
    
    async fn get_location_row(&self, location_id: i32)->Option<LocationRow> {
        let location = sqlx::query_as::<_, LocationRow>(GET_LOCATION_ROW)
            .bind(location_id)
            .fetch_one(self)
            .await.ok();

        location
    }
    
    async fn get_box_row(&self, box_id: i32)->Option<BoxRow> {
        let box_row = sqlx::query_as::<_, BoxRow>(GET_BOX_ROW)
            .bind(box_id)
            .fetch_one(self)
            .await.ok();

        box_row
    }
    
    async fn get_item_row(&self, item_id: i32)->Option<ItemRow> {
        let item_row = sqlx::query_as::<_, ItemRow>(GET_ITEM_ROW)
            .bind(item_id)
            .fetch_one(self)
            .await.ok();

        item_row
    }
    
}

#[cfg(test)]
pub mod sql_lite_wrapper_tests{
    use crate::setup_db;
    use super::*;

    #[tokio::test]
    async fn single_item_query(){
        let pool = setup_db("sqlite::memory:").await.unwrap();
        let location_name = "A2";
        let item_name = "Hammer";
        let item_categories = vec!["tools","metal"];
        let box_number = 1;

        pool.add_location(location_name).await.unwrap();

        pool.insert_box(location_name, box_number, None).await.unwrap();

        pool.insert_item(box_number,item_name,&item_categories).await.unwrap();

        // Query: Find all items in box "Toolbox"
        let items = pool.list_items_in_box(box_number).await.unwrap();
        assert_eq!(items.len(), 1);
        assert_eq!(items[0], item_name);
    }

    #[tokio::test]
    async fn multi_item_ordering_query(){
        let pool = setup_db("sqlite::memory:").await.unwrap();
        let location_name = "A1";
        let item_name1 = "Hammer";
        let item_name2 = "Nails";
        let item_categories1 = vec!["tools","metal"];
        let item_categories2 = vec!["nails","consumable","metal"];
        let box_number = 1;

        pool.add_location(location_name).await.unwrap();

        pool.insert_box(location_name, box_number, None).await.unwrap();

        pool.insert_item(box_number,item_name1,&item_categories1).await.unwrap();
        pool.insert_item(box_number,item_name2, &item_categories2).await.unwrap();

        // Query: Find all items in box "Toolbox"
        let items = pool.list_items_in_box(box_number).await.unwrap();
        assert_eq!(items.len(), 2);
        assert_eq!(items[0], item_name1);
        assert_eq!(items[1], item_name2);
    }

    #[tokio::test]
    async fn item_moving(){
        let pool = setup_db("sqlite::memory:").await.unwrap();
        let location_name_a = "A1";
        let item_name1 = "Hammer";
        let item_name2 = "Nails";
        let item_categories1 = vec!["tools","metal"];
        let item_categories2 = vec!["nails","consumable","metal"];
        let box_number = 1;
        let other_box_number = 2;

        pool.add_location(location_name_a).await.unwrap();

        pool.insert_box(location_name_a, box_number, None).await.unwrap();
        pool.insert_box(location_name_a, other_box_number, None).await.unwrap();

        pool.insert_item(box_number,item_name1,&item_categories1).await.unwrap();
        pool.insert_item(box_number,item_name2, &item_categories2).await.unwrap();

        // Query: Find all items in box "Toolbox"
        let items = pool.list_items_in_box(box_number).await.unwrap();
        assert_eq!(items.len(), 2);
        assert_eq!(items[0], item_name1);
        assert_eq!(items[1], item_name2);
        
        pool.move_item(item_name1, 1, 2).await.unwrap();
        
        let items1 = pool.list_items_in_box(box_number).await.unwrap();
        let items2 = pool.list_items_in_box(other_box_number).await.unwrap();
        assert_eq!(items1.len(),1);
        assert_eq!(items2.len(),1);
        assert_eq!(items1[0], item_name2);
        assert_eq!(items2[0], item_name1);
    }
    #[tokio::test]
    async fn location_lists(){
        let pool = setup_db("sqlite::memory:").await.unwrap();
        assert_eq!(pool.list_locations().await.unwrap().len(), 0);
        pool.add_location("A").await.unwrap();
        assert_eq!(pool.list_locations().await.unwrap().len(), 1);
        pool.add_location("B").await.unwrap();
        assert_eq!(pool.list_locations().await.unwrap().len(), 2);
        pool.add_location("C").await.unwrap();
        assert_eq!(pool.list_locations().await.unwrap().len(), 3);

    }
    #[tokio::test]
    async fn box_lists(){
        let pool = setup_db("sqlite::memory:").await.unwrap();
        let location_name = "A1";
        pool.add_location(location_name).await.unwrap();
        pool.insert_box(location_name, 1, None).await.unwrap();
        assert_eq!(pool.list_boxes_in_location(location_name).await.unwrap().len(), 1);

        pool.insert_box(location_name, 2, None).await.unwrap();
        assert_eq!(pool.list_boxes_in_location(location_name).await.unwrap().len(), 2);
    }

    #[tokio::test]
    async fn box_moving(){
        let pool = setup_db("sqlite::memory:").await.unwrap();
        let location_name_a = "A1";
        let location_name_b = "B1";
        let item_name1 = "Hammer";
        let item_name2 = "Nails";
        let item_categories1 = vec!["tools","metal"];
        let item_categories2 = vec!["nails","consumable","metal"];
        let box_number = 1;
        // Setup:
        pool.add_location(location_name_a).await.unwrap();

        pool.insert_box(location_name_a, box_number, None).await.unwrap();

        pool.insert_item(box_number,item_name1,&item_categories1).await.unwrap();
        pool.insert_item(box_number,item_name2, &item_categories2).await.unwrap();

        // Query: Find all items in box "Toolbox"
        let items = pool.list_items_in_box(box_number).await.unwrap();
        assert_eq!(items.len(),2);
        assert_eq!(items[0], item_name1);
        assert_eq!(items[1], item_name2);

        let boxes_a = pool.list_boxes_in_location(location_name_a).await.unwrap();
        assert_eq!(boxes_a.len(),1);
        assert_eq!(boxes_a[0],box_number);
        assert!(pool.list_boxes_in_location(location_name_b).await.is_err());

        // Change
        pool.add_location(location_name_b).await.unwrap();
        assert!(pool.get_location_id(location_name_b).await.is_ok());

        pool.move_box(box_number, location_name_b).await.unwrap();
        let boxes_a = pool.list_boxes_in_location(location_name_a).await.unwrap();
        let boxes_b = pool.list_boxes_in_location(location_name_b).await.unwrap();
        
        assert_eq!(boxes_a.len(),0);
        assert_eq!(boxes_b.len(),1);
        assert_eq!(boxes_b[0],box_number);

    }

    #[tokio::test]
    async fn find_box(){
        let pool = setup_db("sqlite::memory:").await.unwrap();
        let location_name = "A2";
        let item_name = "Hammer";
        let item_categories = vec!["tools","metal"];
        let box_number = 1;

        pool.add_location(location_name).await.unwrap();

        pool.insert_box(location_name, box_number, None).await.unwrap();

        pool.insert_item(box_number,item_name,&item_categories).await.unwrap();

        let box_numbers = pool.find_item(item_name).await.unwrap();
        assert!(box_numbers.len() == 1);
        assert_eq!(box_numbers[0], box_number)
    }
    #[tokio::test]
    async fn find_item(){
        let pool = setup_db("sqlite::memory:").await.unwrap();
        let location_name = "A2";
        let box_number = 1;

        pool.add_location(location_name).await.unwrap();

        pool.insert_box(location_name, box_number, None).await.unwrap();

        let location = pool.find_box(box_number).await.unwrap();
        assert_eq!(location,location_name);
        
    }

    #[tokio::test]
    async fn list_items_in_location(){
        let pool = setup_db("sqlite::memory:").await.unwrap();
        let location_name = "A1";
        let item_name1 = "Hammer";
        let item_name2 = "Nails";
        let item_categories1 = vec!["tools","metal"];
        let item_categories2 = vec!["nails","consumable","metal"];
        let box_number = 1;

        pool.add_location(location_name).await.unwrap();

        pool.insert_box(location_name, box_number, None).await.unwrap();

        pool.insert_item(box_number,item_name1,&item_categories1).await.unwrap();
        pool.insert_item(box_number,item_name2, &item_categories2).await.unwrap();

        let items = pool.list_items_in_location(location_name).await.unwrap();
        assert_eq!(items.len(), 1);
        assert_eq!(items[0].1.len(), 2);
        assert_eq!(items[0].1[0], "Hammer");
        assert_eq!(items[0].1[1], "Nails");
    }
    #[tokio::test]
    async fn item_exists(){
        let pool = setup_db("sqlite::memory:").await.unwrap();
        let location_name = "A1";
        let item_name1 = "Hammer";
        let item_name2 = "Nails";
        let item_categories1 = vec!["tools","metal"];
        let item_categories2 = vec!["nails","consumable","metal"];
        let box_number = 1;

        pool.add_location(location_name).await.unwrap();

        pool.insert_box(location_name, box_number, None).await.unwrap();

        pool.insert_item(box_number,item_name1,&item_categories1).await.unwrap();
        assert!( pool.item_exists_in_box(box_number, item_name1).await.unwrap() );
        assert!(!pool.item_exists_in_box(box_number, item_name2).await.unwrap() );
        pool.insert_item(box_number,item_name2, &item_categories2).await.unwrap();
        assert!( pool.item_exists_in_box(box_number, item_name1).await.unwrap() );
        assert!( pool.item_exists_in_box(box_number, item_name2).await.unwrap() );
    }

    #[tokio::test]
    async fn box_exists(){
        let pool = setup_db("sqlite::memory:").await.unwrap();
        let location_name = "A1";
        let box_number = 1;

        pool.add_location(location_name).await.unwrap();

        assert!(!pool.box_exists(box_number).await.unwrap());
        assert!(!pool.box_exists_in_location(location_name, box_number).await.unwrap());
        pool.insert_box(location_name, box_number, None).await.unwrap();
        assert!( pool.box_exists(box_number).await.unwrap());
        assert!( pool.box_exists_in_location(location_name, box_number).await.unwrap());


    }
}