import { Link } from "react-router-dom";
import "./Navbar.css";

export default function Navbar() {
    return (
        <nav className="navbar" role="navigation" aria-label="Main Navigation">
            <div className="navbar-left">
                <Link to="/" className="navbar-title">
                    Auger@TA Collaboration Website
                </Link>
            </div>

            <div className="navbar-right">
                <ul className="nav-links">
                    <li><Link to="/">Home</Link></li>
                    <li><Link to="/monitoring">Station Monitoring</Link></li>
                    <li><Link to="/">About</Link></li>
                    <li><Link to="/">Collaborators</Link></li>
                </ul>
            </div>
        </nav>
    );
}
