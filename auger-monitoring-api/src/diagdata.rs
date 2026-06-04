use axum::{
    Json, body::Body, extract::{Path, Query, State}, http::{HeaderValue, StatusCode, header}, response::IntoResponse
};
use rusqlite::params;
use serde::{Deserialize, Serialize};
use r2d2_sqlite::SqliteConnectionManager;
use r2d2::Pool;
use bytes::Bytes;
use tokio_stream::wrappers::ReceiverStream;
use tokio::sync::mpsc;

#[derive(Serialize)]
pub struct DiagData {
    pub no:                 i32,
    pub daq_date:           String,
    pub station_date:       String,
    pub uptime:             i32,
    pub interface_data:     String,
    pub latency:            f32,
    pub socket_stats:       String,
    pub memory_used:        i64,
    pub memory_max:         i64,
    pub memory_details:     String,
    pub swap_used:          i64,
    pub swap_max:           i64,
    pub swap_details:       String,
    pub cpu_load_user:      f32,
    pub cpu_load_system:    f32,
    pub cpu_load_idle:      f32,
    pub load_onem_avg:      f32,
    pub load_fivem_avg:     f32,
    pub load_fifteenm_avg:  f32,
    pub cpu_temp:           f32,
    pub disk_use:           String,
}

type Db = Pool<SqliteConnectionManager>;

#[derive(Deserialize)]
pub struct DateRange {
    pub start: String,
    pub end: String,
}

fn internal_error<E: std::fmt::Debug>(err: E) -> (StatusCode, String) {
    eprintln!("Internal error: {:?}", err);
    (StatusCode::INTERNAL_SERVER_ERROR, "Internal server error".into())
}

pub async fn diag_data_handler(
    State(db): State<Db>,
    Path(station_no): Path<i32>,
    Query(range): Query<DateRange>,
) -> Result<Json<Vec<DiagData>>, (StatusCode, String)> {
    let conn = db.get().map_err(internal_error)?;

    let mut stmt = conn
        .prepare(
            "
            SELECT
                station,
                date,
                station_time,
                uptime,
                interface_data,
                latency,
                socket_stats,
                memory_used,
                memory_max,
                memory_details,
                swap_used,
                swap_max,
                swap_details,
                cpu_load_user,
                cpu_load_system,
                cpu_load_idle,
                load_onemin_avg,
                load_fivemin_avg,
                load_fifteenmin_avg,
                cpu_temp,
                disk_use
            FROM station_data
            WHERE station = ?1
            AND station_time >= ?2
            AND station_time <= ?3
            ORDER BY station_time ASC
            "
        )
        .map_err(internal_error)?;

    let rows = stmt
        .query_map(
            params![station_no, range.start, range.end],
            |row| {
                Ok(DiagData {
                    no:                 row.get::<_, i32>(0)?,
                    daq_date:           row.get::<_, String>(1)?,
                    station_date:       row.get::<_, String>(2)?,
                    uptime:             row.get::<_, i32>(3)?,
                    interface_data:     row.get::<_, String>(4)?,
                    latency:            row.get::<_, f32>(5)?,
                    socket_stats:       row.get::<_, String>(6)?,
                    memory_used:        row.get::<_, i64>(7)?,
                    memory_max:         row.get::<_, i64>(8)?,
                    memory_details:     row.get::<_, String>(9)?,
                    swap_used:          row.get::<_, i64>(10)?,
                    swap_max:           row.get::<_, i64>(11)?,
                    swap_details:       row.get::<_, String>(12)?,
                    cpu_load_user:      row.get::<_, f32>(13)?,
                    cpu_load_system:    row.get::<_, f32>(14)?,
                    cpu_load_idle:      row.get::<_, f32>(15)?,
                    load_onem_avg:      row.get::<_, f32>(16)?,
                    load_fivem_avg:     row.get::<_, f32>(17)?,
                    load_fifteenm_avg:  row.get::<_, f32>(18)?,
                    cpu_temp:           row.get::<_, f32>(19)?,
                    disk_use:           row.get::<_, String>(20)?,
                })
            },
        )
        .map_err(internal_error)?;

    println!("Executed query for station {} with range {} - {}", station_no, range.start, range.end);

    let result: Vec<DiagData> = rows
        .collect::<Result<Vec<_>, _>>()
        .map_err(internal_error)?;

    println!("Fetched {} rows for station {}", result.len(), station_no);

    Ok(Json(result))
}

pub async fn download_diag_csv(
    State(db): State<Db>,
    Path(station_no): Path<i32>,
    Query(range): Query<DateRange>,
) -> Result<impl IntoResponse, (StatusCode, String)> {

    let (tx, rx) = mpsc::channel::<Result<Bytes, std::io::Error>>(16);

    let db = db.clone();
    let start = range.start.clone();
    let end = range.end.clone();

    tokio::task::spawn_blocking(move || {

        let conn = match db.get() {
            Ok(c) => c,
            Err(_) => return,
        };

        let mut stmt = match conn.prepare(
            "
            SELECT
                station,
                date,
                station_time,
                uptime,
                interface_data,
                latency,
                socket_stats,
                memory_used,
                memory_max,
                memory_details,
                swap_used,
                swap_max,
                swap_details,
                cpu_load_user,
                cpu_load_system,
                cpu_load_idle,
                load_onemin_avg,
                load_fivemin_avg,
                load_fifteenmin_avg,
                cpu_temp,
                disk_use
            FROM station_data
            WHERE station = ?1
            AND station_time >= ?2
            AND station_time <= ?3
            ORDER BY station_time ASC
            "
        ) {
            Ok(s) => s,
            Err(_) => return,
        };

        let mut rows = match stmt.query(params![station_no, start, end]) {
            Ok(r) => r,
            Err(_) => return,
        };

        let mut writer = csv::Writer::from_writer(Vec::with_capacity(1024));

        writer.write_record([
            "station","date","station_time","uptime","interface_data",
            "latency","socket_stats","memory_used","memory_max",
            "memory_details","swap_used","swap_max","swap_details",
            "cpu_load_user","cpu_load_system","cpu_load_idle",
            "load_onemin_avg","load_fivemin_avg","load_fifteenmin_avg",
            "cpu_temp","disk_use"
        ]).ok();

        let data = writer.into_inner().unwrap();
        let _ = tx.blocking_send(Ok(Bytes::from(data)));

        while let Ok(Some(row)) = rows.next() {

            let mut writer = csv::Writer::from_writer(Vec::with_capacity(512));

            writer.write_record(&[
                row.get::<_, i32>(0).unwrap().to_string(),
                row.get::<_, String>(1).unwrap(),
                row.get::<_, String>(2).unwrap(),
                row.get::<_, i32>(3).unwrap().to_string(),
                row.get::<_, String>(4).unwrap(),
                row.get::<_, f32>(5).unwrap().to_string(),
                row.get::<_, String>(6).unwrap(),
                row.get::<_, i64>(7).unwrap().to_string(),
                row.get::<_, i64>(8).unwrap().to_string(),
                row.get::<_, String>(9).unwrap(),
                row.get::<_, i64>(10).unwrap().to_string(),
                row.get::<_, i64>(11).unwrap().to_string(),
                row.get::<_, String>(12).unwrap(),
                row.get::<_, f32>(13).unwrap().to_string(),
                row.get::<_, f32>(14).unwrap().to_string(),
                row.get::<_, f32>(15).unwrap().to_string(),
                row.get::<_, f32>(16).unwrap().to_string(),
                row.get::<_, f32>(17).unwrap().to_string(),
                row.get::<_, f32>(18).unwrap().to_string(),
                row.get::<_, f32>(19).unwrap().to_string(),
                row.get::<_, String>(20).unwrap(),
            ]).ok();

            let data = writer.into_inner().unwrap();
            let _ = tx.blocking_send(Ok(Bytes::from(data)));
        }
    });

    let body = Body::from_stream(ReceiverStream::new(rx));

    Ok((
        [
            (header::CONTENT_TYPE, HeaderValue::from_static("text/csv")),
            (
                header::CONTENT_DISPOSITION,
                HeaderValue::from_str(
                    &format!("attachment; filename=\"station_{}.csv\"", station_no)
                ).unwrap(),
            ),
        ],
        body,
    ))
}
