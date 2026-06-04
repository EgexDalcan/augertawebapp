use axum::{Json, extract::State, http::StatusCode};
use r2d2_sqlite::SqliteConnectionManager;
use r2d2::Pool;
use serde::Serialize;

type Db = Pool<SqliteConnectionManager>;

#[derive(Serialize)]
pub struct Station {
    pub station_number: i64,
    pub station_name: String,
}

fn internal_error<E: std::fmt::Debug>(err: E) -> (StatusCode, String) {
    eprintln!("Internal error: {:?}", err);
    (StatusCode::INTERNAL_SERVER_ERROR, "Internal server error".into())
}

pub async fn list_stations(
    State(db): State<Db>,
) -> Result<Json<Vec<Station>>, (StatusCode, String)> {

    let conn = db.get().map_err(internal_error)?;

    let mut stmt = conn.prepare(
        "SELECT station_number, name FROM stations ORDER BY station_number ASC"
    ).map_err(internal_error)?;

    let rows = stmt.query_map([], |row| {
        Ok(Station {
            station_number: row.get(0)?,
            station_name: row.get(1)?,
        })
    }).map_err(internal_error)?;

    let result: Vec<Station> = rows
        .collect::<Result<Vec<_>, _>>()
        .map_err(internal_error)?;

    Ok(Json(result))
}