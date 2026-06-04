import { useEffect, useState } from "react";
import "../../pages/monitoring/MonitoringPage.css";

const useStationMonitoring = (intervalMs = 30000) => {
  const [data, setData] = useState(null);

  useEffect(() => {
    let mounted = true;

    const fetchData = async () => {
      try {
        const res = await fetch("http://localhost:4000/api/stations/realtime");

        if (!res.ok) throw new Error("Failed to fetch station data");

        const json = await res.json();

        if (mounted) setData(json);
      } catch (err) {
        console.warn("Monitoring fetch failed — using mock data", err);

        setData({
          1: { status: 0, latency: 999 },
          2: { status: 0, latency: 999 },
          3: { status: 0, latency: 999 },
          4: { status: 0, latency: 999 },
          5: { status: 0, latency: 999 },
          6: { status: 0, latency: 999 },
          7: { status: 0, latency: 999 },
          8: { status: 0, latency: 999 },
        });
      }
    };

    fetchData();
    const id = setInterval(fetchData, intervalMs);

    return () => {
      mounted = false;
      clearInterval(id);
    };
  }, [intervalMs]);

  return data;
};

/* ---------------- COLOR HELPERS ---------------- */

const getStatusColor = (status = 0) => {
  const g = Math.floor(120 + status * 120);
  const r = Math.floor(200 - status * 200);
  const b = Math.floor(120 + status * 40);
  return `rgb(${r}, ${g}, ${b})`;
};

const getLatencyColor = (latency = 1000) => {
  const capped = Math.min(latency, 1000);
  const r = Math.floor((capped / 5));
  const g = Math.floor(255 - (capped / 5));
  return `rgb(${r}, ${g}, 0)`;
};

/* ---------------- VISUALIZATION ---------------- */

const StationNetwork = () => {
  const stationData = useStationMonitoring(30000);

  const size = 520;
  const centerX = size / 2;
  const centerY = size / 2;
  const radius = 170;

  if (!stationData) return <div className="monitor-card">Loading monitoring…</div>;

  const hexStations = Array.from({ length: 6 }, (_, i) => {
    const angle = (Math.PI / 3) * i - Math.PI / 2;
    return {
      id: i + 1,
      x: centerX + radius * Math.cos(angle),
      y: centerY + radius * Math.sin(angle),
    };
  });

  const station7 = { id: 7, x: centerX - 60, y: centerY };
  const station8 = { id: 8, x: centerX + 60, y: centerY };

  const midpoint = {
    x: (station7.x + station8.x) / 2,
    y: (station7.y + station8.y) / 2,
  };

  return (
    <div className="monitor-card" style={{ marginTop: "1.5rem" }}>
      <h2>Realtime Network Visualization</h2>

      <svg width={size} height={size}>
        {hexStations.map((s) => (
          <line
            key={`line-${s.id}`}
            x1={midpoint.x}
            y1={midpoint.y}
            x2={s.x}
            y2={s.y}
            stroke={getLatencyColor(stationData[s.id]?.latency)}
            strokeWidth="3"
          />
        ))}

        <line
          x1={station7.x}
          y1={station7.y}
          x2={midpoint.x}
          y2={midpoint.y}
          stroke={getLatencyColor(stationData[7]?.latency)}
          strokeWidth="3"
        />

        <line
          x1={midpoint.x}
          y1={midpoint.y}
          x2={station8.x}
          y2={station8.y}
          stroke={getLatencyColor(stationData[8]?.latency)}
          strokeWidth="3"
        />

        {hexStations.map((s) => (
          <g key={s.id}>
            <circle cx={s.x} cy={s.y} r="22" fill={getStatusColor(stationData[s.id]?.status)} />
            <text x={s.x} y={s.y + 5} textAnchor="middle" fontSize="14" fontWeight="600">
              {s.id}
            </text>
          </g>
        ))}

        <g>
          <circle cx={station7.x} cy={station7.y} r="22" fill={getStatusColor(stationData[7]?.status)} />
          <text x={station7.x} y={station7.y + 5} textAnchor="middle" fontSize="14" fontWeight="600">7</text>
        </g>

        <g>
          <circle cx={station8.x} cy={station8.y} r="22" fill={getStatusColor(stationData[8]?.status)} />
          <text x={station8.x} y={station8.y + 5} textAnchor="middle" fontSize="14" fontWeight="600">8</text>
        </g>
      </svg>
    </div>
  );
};

export default StationNetwork;