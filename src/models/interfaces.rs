use diesel::{result::Error, PgConnection};

pub trait db_model {
    fn insert(&self, connection: PgConnection) -> Result<(), Error>;
    fn get_by_name(&self,connection: PgConnection, name: String ) -> Vec<Self> where Self: Sized;
    fn get_by_id(&self,connection: PgConnection, id: i32 ) -> Vec<Self> where Self: Sized;
}