use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .get_connection()
            .execute_unprepared(
                r#"
                CREATE TABLE IF NOT EXISTS provinces (
                    id BIGINT PRIMARY KEY,
                    name VARCHAR(255) NOT NULL
                );
                "#,
            )
            .await?;

        manager
            .get_connection()
            .execute_unprepared(
                r#"
                CREATE TABLE IF NOT EXISTS districts (
                    id BIGINT PRIMARY KEY,
                    name VARCHAR(255) NOT NULL,
                    province_id BIGINT NOT NULL,
                    longitude DOUBLE PRECISION,
                    latitude DOUBLE PRECISION,
                    CONSTRAINT fk_districts_province_id
                        FOREIGN KEY (province_id)
                        REFERENCES provinces (id)
                        ON DELETE RESTRICT
                        ON UPDATE CASCADE
                );
                "#,
            )
            .await?;

        manager
            .get_connection()
            .execute_unprepared(
                r#"
                CREATE TABLE IF NOT EXISTS subdistricts (
                    id BIGINT PRIMARY KEY,
                    name VARCHAR(255) NOT NULL,
                    district_id BIGINT NOT NULL,
                    longitude DOUBLE PRECISION,
                    latitude DOUBLE PRECISION,
                    CONSTRAINT fk_subdistricts_district_id
                        FOREIGN KEY (district_id)
                        REFERENCES districts (id)
                        ON DELETE RESTRICT
                        ON UPDATE CASCADE
                );
                "#,
            )
            .await?;

        manager
            .get_connection()
            .execute_unprepared(
                r#"
                CREATE TABLE IF NOT EXISTS villages (
                    id BIGINT PRIMARY KEY,
                    name VARCHAR(255) NOT NULL,
                    subdistrict_id BIGINT NOT NULL,
                    longitude DOUBLE PRECISION,
                    latitude DOUBLE PRECISION,
                    CONSTRAINT fk_villages_subdistrict_id
                        FOREIGN KEY (subdistrict_id)
                        REFERENCES subdistricts (id)
                        ON DELETE RESTRICT
                        ON UPDATE CASCADE
                );
                "#,
            )
            .await?;

        manager
            .get_connection()
            .execute_unprepared(
                r#"
                CREATE INDEX IF NOT EXISTS idx_districts_province_id ON districts (province_id);
                CREATE INDEX IF NOT EXISTS idx_subdistricts_district_id ON subdistricts (district_id);
                CREATE INDEX IF NOT EXISTS idx_villages_subdistrict_id ON villages (subdistrict_id);
                "#,
            )
            .await?;

        Ok(())
    }

    async fn down(&self, _manager: &SchemaManager) -> Result<(), DbErr> {
        Ok(())
    }
}
