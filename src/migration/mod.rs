mod m20260420_000001_create_region_schema;
mod m20260420_000002_add_coordinates_columns;
mod m20260420_000003_ensure_region_tables_exist;

use sea_orm_migration::prelude::*;

pub struct Migrator;

#[async_trait::async_trait]
impl MigratorTrait for Migrator {
    fn migrations() -> Vec<Box<dyn MigrationTrait>> {
        vec![
            Box::new(m20260420_000001_create_region_schema::Migration),
            Box::new(m20260420_000002_add_coordinates_columns::Migration),
            Box::new(m20260420_000003_ensure_region_tables_exist::Migration),
        ]
    }
}
