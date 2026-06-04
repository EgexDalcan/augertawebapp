use std::collections::HashMap;

use axum::Json;
use serde::Serialize;
use r2d2_sqlite::SqliteConnectionManager;
use r2d2::Pool;

type Db = Pool<SqliteConnectionManager>;

#[derive(Serialize)]
pub struct StationRealtime {
    status: f64,
    latency: f64,
}

use axum::http::StatusCode;

fn internal_error<E: std::fmt::Debug>(err: E) -> (StatusCode, String) {
    eprintln!("Internal error: {:?}", err);
    (StatusCode::INTERNAL_SERVER_ERROR, "Internal server error".into())
}

pub async fn realtime_handler(
    axum::extract::State(db): axum::extract::State<Db>,
) -> Result<Json<HashMap<i64, StationRealtime>>, (StatusCode, String)> {
    let conn = db.get().map_err(internal_error)?;

    let mut stmt = conn
        .prepare(
            "
        SELECT
            s.station_number,
            s.last_alive,
            r.latency
        FROM stations s
        LEFT JOIN station_realtime_data r
        ON s.station_number = r.station
        ",
        )
        .unwrap();

    let rows = stmt
        .query_map([], |row| {
            Ok((
                row.get::<_, i64>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, Option<f64>>(2)?,
            ))
        })
        .unwrap();

    let now = chrono::Utc::now().timestamp() as f64;

    let mut result = HashMap::new();

    for row in rows {
        let (station_number, last_alive, latency) = row.unwrap();

        let last_alive_ts =
            chrono::DateTime::parse_from_rfc3339(&last_alive)
                .map(|d| d.timestamp() as f64)
                .unwrap_or(now);

        let seconds = now - last_alive_ts;

        let mut status = 1.0 - seconds / 120.0;
        status = status.clamp(0.0, 1.0);

        result.insert(
            station_number,
            StationRealtime {
                status,
                latency: latency.unwrap_or(999.0),
            },
        );
    }

    Ok(Json(result))
}
