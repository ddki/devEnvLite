use std::path::Path;

use migration::{Migrator, MigratorTrait};
use sea_orm::{Database, DatabaseConnection};

pub fn database_url(data_dir: &str) -> String {
	let db_path = Path::new(data_dir).join("db.sqlite");
	let normalized = db_path.to_string_lossy().replace('\\', "/");
	format!("sqlite://{normalized}?mode=rwc")
}

pub async fn connect_database(url: &str) -> anyhow::Result<DatabaseConnection> {
	let db_conn = Database::connect(url).await?;
	Migrator::up(&db_conn, None).await?;
	Ok(db_conn)
}
