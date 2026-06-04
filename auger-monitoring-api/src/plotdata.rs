use axum::{
    extract::{Path, Query, State},
    http::{StatusCode, header},
    response::IntoResponse,
};
use bytes::Bytes;
use r2d2::Pool;
use r2d2_sqlite::SqliteConnectionManager;
use rusqlite::params;
use serde::Deserialize;
use serde_json::json;
use std::process::{Command, Stdio};

type Db = Pool<SqliteConnectionManager>;

const ALLOWED_COLUMNS: &[(&str, &str)] = &[
    ("cpu_temp", "CPU Temperature (°C)"),
    ("latency", "Network Latency (ms)"),
    ("memory_used", "Memory Used (bytes)"),
    ("swap_used", "Swap Used (bytes)"),
    ("cpu_load_user", "CPU User Load (%)"),
    ("load_onemin_avg", "1-Minute Load Average (#)"),
    ("station_time", "Station Time (UTC)"),
    ("time_of_day", "Time of Day"),
    ("month_of_year", "Month of Year"),
];

#[derive(Deserialize)]
pub struct PlotRequest {
    pub x: String,
    pub y: String,
    pub start: String,
    pub end: String,
    pub trace: Option<bool>,
    pub logx: Option<bool>,
    pub logy: Option<bool>,
}

fn validate_column(col: &str) -> Result<&str, (StatusCode, String)> {
    if ALLOWED_COLUMNS.iter().any(|(c, _)| *c == col) {
        Ok(col)
    } else {
        Err((StatusCode::BAD_REQUEST, format!("Invalid column: {}", col)))
    }
}

pub async fn plot_handler(
    State(db): State<Db>,
    Path(station_no): Path<i32>,
    Query(req): Query<PlotRequest>,
) -> impl IntoResponse {
    let x_col = match validate_column(&req.x) {
        Ok(c) => c,
        Err(e) => return e.into_response(),
    };
    let y_col = match validate_column(&req.y) {
        Ok(c) => c,
        Err(e) => return e.into_response(),
    };

    let x_col_readable = ALLOWED_COLUMNS
        .iter()
        .find(|(c, _)| *c == x_col)
        .map(|(_, r)| *r)
        .unwrap_or(x_col);
    let y_col_readable = ALLOWED_COLUMNS
        .iter()
        .find(|(c, _)| *c == y_col)
        .map(|(_, r)| *r)
        .unwrap_or(y_col);

    let conn = match db.get() {
        Ok(c) => c,
        Err(_) => {
            return (StatusCode::INTERNAL_SERVER_ERROR, "DB connection failed").into_response();
        }
    };

    let (query, mode) = if x_col == "time_of_day" {
        (
            format!(
                "SELECT strftime('%H:%M', station_time), AVG({}) 
                FROM station_data 
                WHERE station = ?1 AND station_time >= ?2 AND station_time <= ?3 
                GROUP BY 1 ORDER BY 1",
                y_col
            ),
            "time_of_day"
        )
        } else if x_col == "month_of_year" {
        (
            format!(
                "SELECT station_time, {} 
                FROM station_data
                WHERE station = ?1 
                AND station_time >= ?2 
                AND station_time <= ?3
                ORDER BY station_time ASC",
                y_col
            ),
            "day_of_year"
        )
        } else {
        (
            format!(
                "SELECT {}, {} 
                FROM station_data 
                WHERE station = ?1 AND station_time >= ?2 AND station_time <= ?3 
                ORDER BY station_time ASC",
                x_col, y_col
            ),
            "normal"
        )
    };

    let mut stmt = match conn.prepare(query.as_str()) {
        Ok(s) => s,
        Err(_) => {
            return (StatusCode::INTERNAL_SERVER_ERROR, "Failed to prepare query").into_response();
        }
    };

    let rows = match stmt.query_map(params![station_no, req.start, req.end], |row| {
        Ok((
            row.get::<_, String>(0)?,
            row.get::<_, f64>(1)?,
        ))
    }) {
        Ok(r) => r,
        Err(_) => {
            return (StatusCode::INTERNAL_SERVER_ERROR, "Query failed").into_response();
        }
    };

    let mut x_data = Vec::new();
    let mut y_data = Vec::new();
    for row in rows {
        if let Ok((x, y)) = row {
            x_data.push(x);
            y_data.push(y);
        }
    }

    let py_input = json!({
        "station_no": station_no,
        "x": x_data,
        "y": y_data,
        "x_label": x_col_readable,
        "y_label": y_col_readable,
        "trace": req.trace.unwrap_or(false),
        "logx": req.logx.unwrap_or(false),
        "logy": req.logy.unwrap_or(false),
        "mode": mode,
    });

    let mut py = match Command::new("python3")
        .arg("plot.py")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
    {
        Ok(p) => p,
        Err(_) => {
            return (StatusCode::INTERNAL_SERVER_ERROR, "Failed to start Python").into_response();
        }
    };

    use std::io::Write;
    if let Some(mut stdin) = py.stdin.take() {
        let _ = stdin.write_all(py_input.to_string().as_bytes());
    }

    let output = match py.wait_with_output() {
        Ok(o) => o,
        Err(_) => {
            return (StatusCode::INTERNAL_SERVER_ERROR, "Python execution failed").into_response();
        }
    };

    (
        [(header::CONTENT_TYPE, "image/png")],
        Bytes::from(output.stdout),
    )
        .into_response()
}
