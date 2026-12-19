use laravel::db::seeder;

mod test_data;

pub use test_data::test_data;

#[seeder(default)]
pub async fn database() -> laravel::Result<()> {
    Ok(())
}
