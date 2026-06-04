import { useState, useEffect } from "react";
import "../../pages/monitoring/MonitoringPage.css";

const allowedColumns = [
  { value: "cpu_temp", label: "CPU Temperature" },
  { value: "latency", label: "Network Latency" },
  { value: "memory_used", label: "Memory Used" },
  { value: "swap_used", label: "Swap Used" },
  { value: "cpu_load_user", label: "CPU User Load" },
  { value: "load_onemin_avg", label: "1-Minute Load Average" },
  { value: "station_time", label: "Station Time" },
  { value: "time_of_day", label: "Time of Day" },
  { value: "month_of_year", label: "Month of Year" }
];

function StationPlotting() {
  const [station, setStation] = useState(1);
  const [stations, setStations] = useState([]);
  const [xAxis, setXAxis] = useState("station_time");
  const [yAxis, setYAxis] = useState("cpu_temp");
  const [start, setStart] = useState("2026-01-15T00:00:00");
  const [end, setEnd] = useState("2026-01-16T00:00:00");
  const [trace, setTrace] = useState(false);
  const [logx, setLogx] = useState(false);
  const [logy, setLogy] = useState(false);
  const [plotSrc, setPlotSrc] = useState("");

  const generatePlot = () => {
    setPlotSrc(plotUrl);
  };


  // Convert to full ISO string with seconds
    const formatDatetimeForApi = (dt) => {
        if (!dt) return "";
        if (dt.length === 16) {
            return dt + ":00";
        }
        return dt;
    };

  const plotUrl = `http://localhost:4000/api/stations/${station}/plot?x=${xAxis}&y=${yAxis}&start=${formatDatetimeForApi(start)}&end=${formatDatetimeForApi(end)}&trace=${trace}`;

  useEffect(() => {
    fetch("http://localhost:4000/api/stations")
      .then(res => res.json())
      .then(data => {
        setStations(data);

        // auto-select first station
        if (data.length > 0) {
          setStation(data[0].station_number);
        }
      })
      .catch(err => {
        console.error("Failed to fetch stations", err);
      });
  }, []);

  const downloadPlot = async () => {
    if (!plotSrc) return;

    try {
      const res = await fetch(plotSrc);
      const blob = await res.blob();

      const url = window.URL.createObjectURL(blob);

      const a = document.createElement("a");
      a.href = url;
      a.download = `station_${station}_plot.png`;
      document.body.appendChild(a);
      a.click();
      a.remove();

      window.URL.revokeObjectURL(url);
    } catch (err) {
      console.error("Download failed", err);
    }
  };

  return (
    <div style={{ margin: 20 }}>
      <h2>Station Plot</h2>

      <div style={{ display: "flex", gap: 20, marginTop: 10 }}>
        <div>
          <label>Station:</label>
          <select
            value={station}
            onChange={(e) => setStation(Number(e.target.value))}
          >
            {stations.map(s => (
              <option key={s.station_number} value={s.station_number}>
                Station {s.station_number} - {s.station_name}
              </option>
            ))}
          </select>
        </div>
        <div>
          <label>X Axis:</label>
          <select value={xAxis} onChange={(e) => setXAxis(e.target.value)}>
            {allowedColumns.map(c => (
              <option key={c.value} value={c.value}>
                {c.label}
              </option>
            ))}
          </select>
        </div>
        <div>
            <label>Log X:</label>
            <input
                type="checkbox"
                checked={logx}
                onChange={(e) => setLogx(e.target.checked)}
            />
        </div>

        <div>
          <label>Y Axis:</label>
          <select value={yAxis} onChange={(e) => setYAxis(e.target.value)}>
            {allowedColumns.map(c => (
              <option key={c.value} value={c.value}>
                {c.label}
              </option>
            ))}
          </select>
        </div>

        <div>
            <label>Log Y:</label>
            <input
                type="checkbox"
                checked={logy}
                onChange={(e) => setLogy(e.target.checked)}
            />
        </div>

        <div>
            <label>Trace:</label>
            <input
                type="checkbox"
                checked={trace}
                onChange={(e) => setTrace(e.target.checked)}
            />
        </div>
      </div>

      <div style={{ display: "flex", gap: 20, marginTop: 20 }}>
        <div>
          <label>Start Date & Time:</label>
          <input
            type="datetime-local"
            value={start}
            onChange={(e) => setStart(e.target.value)}
          />
        </div>

        <div>
          <label>End Date & Time:</label>
          <input
            type="datetime-local"
            value={end}
            onChange={(e) => setEnd(e.target.value)}
          />
        </div>
        <button onClick={generatePlot}>Generate Plot</button>
        <button onClick={downloadPlot} disabled={!plotSrc}>
          Download Plot
        </button>
      </div>

      

      <div style={{ marginTop: 20 }}>
        <img src={plotSrc} alt="Press the button to generate the plot" />
      </div>
    </div>
  );
}

export default StationPlotting;