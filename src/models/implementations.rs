use crate::models::{interfaces::db_model, postgres_models::User};

impl db_model for User {
    fn insert(&self, connection: diesel::PgConnection) -> Result<(), diesel::result::Error> {
        todo!()
    }

    fn get_by_name(&self,connection: diesel::PgConnection, name: String ) -> Vec<Self> where Self: Sized {
        todo!()
    }

    fn get_by_id(&self,connection: diesel::PgConnection, id: i32 ) -> Vec<Self> where Self: Sized {
        todo!()
    }
}