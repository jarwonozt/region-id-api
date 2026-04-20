use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .create_table(
                Table::create()
                    .table(Provinces::Table)
                    .if_not_exists()
                    .col(
                        ColumnDef::new(Provinces::Id)
                            .big_integer()
                            .not_null()
                            .primary_key(),
                    )
                    .col(ColumnDef::new(Provinces::Name).string_len(255).not_null())
                    .to_owned(),
            )
            .await?;

        manager
            .create_table(
                Table::create()
                    .table(Districts::Table)
                    .if_not_exists()
                    .col(
                        ColumnDef::new(Districts::Id)
                            .big_integer()
                            .not_null()
                            .primary_key(),
                    )
                    .col(ColumnDef::new(Districts::Name).string_len(255).not_null())
                    .col(ColumnDef::new(Districts::ProvinceId).big_integer().not_null())
                    .col(ColumnDef::new(Districts::Longitude).double().null())
                    .col(ColumnDef::new(Districts::Latitude).double().null())
                    .foreign_key(
                        ForeignKey::create()
                            .name("fk_districts_province_id")
                            .from(Districts::Table, Districts::ProvinceId)
                            .to(Provinces::Table, Provinces::Id)
                            .on_delete(ForeignKeyAction::Restrict)
                            .on_update(ForeignKeyAction::Cascade),
                    )
                    .to_owned(),
            )
            .await?;

        manager
            .create_table(
                Table::create()
                    .table(Subdistricts::Table)
                    .if_not_exists()
                    .col(
                        ColumnDef::new(Subdistricts::Id)
                            .big_integer()
                            .not_null()
                            .primary_key(),
                    )
                    .col(ColumnDef::new(Subdistricts::Name).string_len(255).not_null())
                    .col(ColumnDef::new(Subdistricts::DistrictId).big_integer().not_null())
                    .col(ColumnDef::new(Subdistricts::Longitude).double().null())
                    .col(ColumnDef::new(Subdistricts::Latitude).double().null())
                    .foreign_key(
                        ForeignKey::create()
                            .name("fk_subdistricts_district_id")
                            .from(Subdistricts::Table, Subdistricts::DistrictId)
                            .to(Districts::Table, Districts::Id)
                            .on_delete(ForeignKeyAction::Restrict)
                            .on_update(ForeignKeyAction::Cascade),
                    )
                    .to_owned(),
            )
            .await?;

        manager
            .create_table(
                Table::create()
                    .table(Villages::Table)
                    .if_not_exists()
                    .col(
                        ColumnDef::new(Villages::Id)
                            .big_integer()
                            .not_null()
                            .primary_key(),
                    )
                    .col(ColumnDef::new(Villages::Name).string_len(255).not_null())
                    .col(ColumnDef::new(Villages::SubdistrictId).big_integer().not_null())
                    .col(ColumnDef::new(Villages::Longitude).double().null())
                    .col(ColumnDef::new(Villages::Latitude).double().null())
                    .foreign_key(
                        ForeignKey::create()
                            .name("fk_villages_subdistrict_id")
                            .from(Villages::Table, Villages::SubdistrictId)
                            .to(Subdistricts::Table, Subdistricts::Id)
                            .on_delete(ForeignKeyAction::Restrict)
                            .on_update(ForeignKeyAction::Cascade),
                    )
                    .to_owned(),
            )
            .await?;

        manager
            .create_index(
                Index::create()
                    .name("idx_districts_province_id")
                    .table(Districts::Table)
                    .col(Districts::ProvinceId)
                    .if_not_exists()
                    .to_owned(),
            )
            .await?;

        manager
            .create_index(
                Index::create()
                    .name("idx_subdistricts_district_id")
                    .table(Subdistricts::Table)
                    .col(Subdistricts::DistrictId)
                    .if_not_exists()
                    .to_owned(),
            )
            .await?;

        manager
            .create_index(
                Index::create()
                    .name("idx_villages_subdistrict_id")
                    .table(Villages::Table)
                    .col(Villages::SubdistrictId)
                    .if_not_exists()
                    .to_owned(),
            )
            .await?;

        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .drop_table(Table::drop().table(Villages::Table).to_owned())
            .await?;

        manager
            .drop_table(Table::drop().table(Subdistricts::Table).to_owned())
            .await?;

        manager
            .drop_table(Table::drop().table(Districts::Table).to_owned())
            .await?;

        manager
            .drop_table(Table::drop().table(Provinces::Table).to_owned())
            .await?;

        Ok(())
    }
}

#[derive(DeriveIden)]
enum Provinces {
    Table,
    Id,
    Name,
}

#[derive(DeriveIden)]
enum Districts {
    Table,
    Id,
    Name,
    ProvinceId,
    Longitude,
    Latitude,
}

#[derive(DeriveIden)]
enum Subdistricts {
    Table,
    Id,
    Name,
    DistrictId,
    Longitude,
    Latitude,
}

#[derive(DeriveIden)]
enum Villages {
    Table,
    Id,
    Name,
    SubdistrictId,
    Longitude,
    Latitude,
}
