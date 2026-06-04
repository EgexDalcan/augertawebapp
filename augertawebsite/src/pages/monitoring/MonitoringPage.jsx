import "./MonitoringPage.css";
import StationNetwork from "../../modules/station_visuals/StationNetwork";
import PlotViewer from "../../modules/station_visuals/StationPlotting";

const MonitoringPage = () => {
  return (
    <div className="monitoring-page">
      <div className="monitoring-container">
        <h1 className="monitoring-title">Station Monitoring</h1>

        <div className="monitoring-grid">
          <StationNetwork />

          <div className="monitor-card">
            <h2>Generate Plots</h2>
            <p>
              Create diagnostic plots from recorded detector and raspberry pi data.
              <PlotViewer />
            </p>
          </div>

          <div className="monitor-card">
            <h2>Raw Data Download</h2>
            <p>
              Access archived station data for offline analysis and verification.
            </p>
          </div>
        </div>
      </div>
    </div>
  );
};

export default MonitoringPage;
