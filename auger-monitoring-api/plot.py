#!/usr/bin/env python3

import sys
import json
import matplotlib.pyplot as plt
import matplotlib.dates as mdates
from datetime import datetime
import io

data = json.load(sys.stdin)

x = data["x"]
y = data["y"]

x_label = data["x_label"]
y_label = data["y_label"]

mode = data.get("mode", "normal")

title = f"Station {data['station_no']} — {y_label} vs {x_label}"

def parse_time(t):
    try:
        if ":" in t and len(t) <= 5:
            return datetime.strptime(t, "%H:%M")
        
        t = t.split("+")[0]
        t = t.split(".")[0]
        return datetime.fromisoformat(t)
    except:
        return t

plt.figure(figsize=(10,5))

# ---------------- LOG SCALES ----------------
if data["logx"]:
    plt.xscale("log")

if data["logy"]:
    plt.yscale("log")

# ---------------- DAY OF YEAR ----------------
if mode == "day_of_year":

    def to_day_of_year(dt):
        start = datetime(dt.year, 1, 1)
        return (dt - start).total_seconds() / 86400.0

    x_dt = [parse_time(v) for v in x]
    x_numeric = [to_day_of_year(d) for d in x_dt]

    if data["trace"]:
        plt.plot(x_numeric, y, marker="o")
    else:
        plt.scatter(x_numeric, y)

    # Month ticks
    month_starts = [datetime(2026, m, 1) for m in range(1, 13)]
    month_positions = [(d - datetime(d.year, 1, 1)).days for d in month_starts]

    month_labels = ["Jan","Feb","Mar","Apr","May","Jun",
                    "Jul","Aug","Sep","Oct","Nov","Dec"]

    plt.xticks(month_positions, month_labels)

# ---------------- TIME OF DAY ----------------
elif mode == "time_of_day":

    x_dt = [datetime.strptime(v, "%H:%M") for v in x]

    if data["trace"]:
        plt.plot(x_dt, y, marker="o")
    else:
        plt.scatter(x_dt, y)

    ax = plt.gca()
    ax.xaxis.set_major_formatter(mdates.DateFormatter("%H:%M"))
    plt.xticks(rotation=45)

# ---------------- NORMAL ----------------
else:
    x_dt = [parse_time(v) for v in x]

    if data["trace"]:
        plt.plot(x_dt, y, marker="o")
    else:
        plt.scatter(x_dt, y)

    # ONLY here apply full datetime formatting
    if isinstance(x_dt[0], datetime):
        ax = plt.gca()
        ax.xaxis.set_major_formatter(mdates.DateFormatter("%Y-%m-%d %H:%M:%S"))
        plt.gcf().autofmt_xdate()

# ---------------- LABELS ----------------
plt.xlabel(x_label)
plt.ylabel(y_label)
plt.title(title)
plt.grid()

plt.tight_layout()

buf = io.BytesIO()
plt.savefig(buf, format="png")
buf.seek(0)

sys.stdout.buffer.write(buf.read())