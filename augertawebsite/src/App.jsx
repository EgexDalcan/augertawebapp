import { BrowserRouter, Routes, Route } from "react-router-dom";

import Navbar from "./modules/navbar/Navbar";

import HomePage from "./pages/homepage/HomePage";
import MonitoringPage from "./pages/monitoring/MonitoringPage";

import "./App.css";

function App() {
    return (
        <BrowserRouter>
            <div className="app">
                <Navbar />

                <main className="app-content">
                    <Routes>
                        <Route path="/" element={<HomePage />} />
                        <Route path="/monitoring" element={<MonitoringPage />} />
                    </Routes>
                </main>
            </div>
        </BrowserRouter>
    );
}

export default App;