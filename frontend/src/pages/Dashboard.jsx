import { useState, useEffect } from "react";
import axios from "axios";
import "../App.css"; // We keep using App.css for now or move styles
import DynamicForm from "../components/DynamicForm";
import ExplanationView from "../components/ExplanationView";
import { useAuth } from "../context/AuthContext";

const API_URL = import.meta.env.VITE_API_URL || "http://localhost:3000";

function Dashboard() {
    const { user, logout } = useAuth();
    const [view, setView] = useState("dashboard"); // 'dashboard' or 'predict'
    const [stats, setStats] = useState(null);
    const [loadingStats, setLoadingStats] = useState(true);

    const [form, setForm] = useState({});
    const [result, setResult] = useState(null);
    const [explanation, setExplanation] = useState(null);
    const [loading, setLoading] = useState(false);
    const [driverView, setDriverView] = useState("global");

    useEffect(() => {
        fetchStats();
        const interval = setInterval(fetchStats, 5000);
        return () => clearInterval(interval);
    }, []);

    const fetchStats = async () => {
        try {
            // API client now sends token via AuthContext interceptor
            const res = await axios.get(`${API_URL}/stats`);
            setStats(res.data);
        } catch (err) {
            console.error("Failed to fetch stats", err);
        } finally {
            setLoadingStats(false);
        }
    };

    const handlePredict = async (formData) => {
        setLoading(true);
        setResult(null);
        setExplanation(null);

        try {
            const predRes = await axios.post(`${API_URL}/predict`, {
                data: formData
            });
            setResult(predRes.data);

            try {
                const expRes = await axios.post(`${API_URL}/explain`, {
                    data: formData
                });
                setExplanation(expRes.data);
            } catch (expErr) {
                console.warn("Explanation failed:", expErr);
            }

            fetchStats();
        } catch (err) {
            console.error("Prediction failed", err);
            alert("Analysis failed. Please check your inputs and API status.");
        } finally {
            setLoading(false);
        }
    };

    const circumference = 2 * Math.PI * 80;
    const strokeDashoffset = result
        ? circumference - (result.churn_probability * circumference)
        : circumference;

    return (
        <div className="layout">
            <aside className="sidebar">
                <div className="nav-brand">
                    <div className="logo-spark">✦</div>
                    <h1>ChurnAI</h1>
                </div>
                <nav className="nav-items">
                    <div
                        className={`nav-item ${view === "dashboard" ? "active" : ""}`}
                        onClick={() => setView("dashboard")}
                    >
                        <span>📊</span> Dashboard
                    </div>
                    <div
                        className={`nav-item ${view === "predict" ? "active" : ""}`}
                        onClick={() => setView("predict")}
                    >
                        <span>🧠</span> Predictor
                    </div>
                </nav>

                <div style={{ marginTop: 'auto', padding: '1rem' }}>
                    <div style={{ fontSize: '0.8rem', color: '#94a3b8', marginBottom: '0.5rem' }}>
                        Logged in as<br />
                        <strong style={{ color: 'white' }}>{user?.email}</strong>
                    </div>
                    <button
                        onClick={logout}
                        style={{
                            width: '100%',
                            padding: '0.5rem',
                            background: 'rgba(255,255,255,0.1)',
                            border: 'none',
                            borderRadius: '0.25rem',
                            color: '#fca5a5',
                            cursor: 'pointer'
                        }}
                    >
                        Sign Out
                    </button>
                </div>
            </aside>

            <main className="main-content">
                <div className="container">
                    {view === "dashboard" ? (
                        <div className="dashboard-view">
                            <header className="header" style={{ textAlign: 'left' }}>
                                <h1>Analytics Dashboard</h1>
                                <p>Company Workspace: {stats ? 'My Company' : 'Loading...'}</p>
                            </header>

                            {loadingStats ? (
                                <div className="stat-label">Loading insights...</div>
                            ) : stats ? (
                                <>
                                    <div className="stats-grid">
                                        <div className="stat-card" style={{ borderLeft: '4px solid var(--primary)' }}>
                                            <div className="stat-label">Live Predictions</div>
                                            <div className="stat-value">{stats.live_count || 0}</div>
                                        </div>
                                        <div className="stat-card">
                                            <div className="stat-label">Live Churn Rate</div>
                                            <div className="stat-value">
                                                {stats.live_churn_rate !== null && stats.live_churn_rate !== undefined
                                                    ? `${(stats.live_churn_rate * 100).toFixed(1)}%`
                                                    : `${(stats.training_churn_rate * 100).toFixed(1)}%*`}
                                            </div>
                                            {(!stats.live_churn_rate && stats.live_churn_rate !== 0) && (
                                                <div className="stat-label" style={{ fontSize: '10px', marginTop: '4px' }}>
                                                    *Training data
                                                </div>
                                            )}
                                        </div>
                                        <div className="stat-card" style={{ borderLeft: stats.live_auc ? '4px solid var(--success)' : '4px solid var(--muted)' }}>
                                            <div className="stat-label">
                                                {stats.live_auc ? '🔴 Live AUC' : 'Model AUC (Training)'}
                                            </div>
                                            <div className="stat-value">
                                                {stats.live_auc !== null && stats.live_auc !== undefined
                                                    ? stats.live_auc.toFixed(3)
                                                    : stats.training_auc?.toFixed(3)}
                                            </div>
                                            {stats.live_auc && (
                                                <div className="stat-label" style={{ fontSize: '10px', marginTop: '4px', color: 'var(--success)' }}>
                                                    ✨ Dynamic ({stats.live_sample_size} samples)
                                                </div>
                                            )}
                                        </div>
                                    </div>

                                    <div className="dashboard-sections">
                                        <section className="section-card">
                                            <h3>Recent Activity</h3>
                                            <div className="history-list">
                                                {stats.live_history && stats.live_history.length > 0 ? (
                                                    stats.live_history.slice().reverse().map((item, i) => (
                                                        <div key={i} className="history-item">
                                                            <div className="history-main">
                                                                <span className="history-time">
                                                                    {new Date(item.timestamp).toLocaleTimeString()}
                                                                </span>
                                                                <span className="history-data">
                                                                    {item.input.Contract}, ${item.input.MonthlyCharges}
                                                                </span>
                                                            </div>
                                                            <div className="history-result" style={{
                                                                color: item.prediction === 1 ? 'var(--danger)' : 'var(--success)',
                                                                background: item.prediction === 1 ? 'rgba(239, 68, 68, 0.1)' : 'rgba(16, 185, 129, 0.1)'
                                                            }}>
                                                                {(item.probability * 100).toFixed(1)}%
                                                            </div>
                                                        </div>
                                                    ))
                                                ) : (
                                                    <div className="stat-label" style={{ textAlign: 'center', padding: '40px 0' }}>
                                                        No predictions logged yet.
                                                    </div>
                                                )}
                                            </div>
                                        </section>

                                        {/* Reuse other sections but omitted for brevity in this specific copy if unchanged, 
                        but to be safe I will assume other sections are same. 
                        I will copy them now. */}
                                        <section className="section-card">
                                            <div className="section-header">
                                                <h3>Churn Drivers</h3>
                                                <div className="toggle-group">
                                                    <div
                                                        className={`toggle-btn ${driverView === "global" ? "active" : ""}`}
                                                        onClick={() => setDriverView("global")}
                                                    >
                                                        MODELS
                                                    </div>
                                                    <div
                                                        className={`toggle-btn ${driverView === "session" ? "active" : ""}`}
                                                        onClick={() => setDriverView("session")}
                                                    >
                                                        SESSION
                                                    </div>
                                                </div>
                                            </div>
                                            <div className="chart-bar-list">
                                                {(driverView === "global" ? stats.feature_importance : stats.live_drivers)?.map((item, i) => (
                                                    <div key={i} className="chart-bar-item">
                                                        <div className="chart-bar-header">
                                                            <span>{item.feature}</span>
                                                            <span>{(item.importance * 100).toFixed(1)}%</span>
                                                        </div>
                                                        <div className="chart-bar-bg">
                                                            <div
                                                                className="chart-bar-fill"
                                                                style={{ width: `${(item.importance / (driverView === "global" ? stats.feature_importance[0].importance : stats.live_drivers[0]?.importance || 1)) * 100}%` }}
                                                            ></div>
                                                        </div>
                                                    </div>
                                                ))}
                                                {driverView === "session" && (!stats.live_drivers || stats.live_drivers.length === 0) && (
                                                    <div className="stat-label" style={{ textAlign: 'center', padding: '20px 0' }}>
                                                        Make more predictions to see live correlations.
                                                    </div>
                                                )}
                                            </div>
                                        </section>

                                        <section className="section-card" style={{ display: 'flex', flexDirection: 'column', justifyContent: 'center', alignItems: 'center' }}>
                                            <h3>Retention Health</h3>
                                            <div className="gauge-container" style={{ marginBottom: 0 }}>
                                                <svg className="gauge-svg" width="180" height="180" viewBox="0 0 180 180">
                                                    <circle className="gauge-bg" cx="90" cy="90" r="80" />
                                                    <circle
                                                        className="gauge-fill"
                                                        cx="90"
                                                        cy="90"
                                                        r="80"
                                                        stroke="var(--success)"
                                                        style={{
                                                            strokeDasharray: circumference,
                                                            strokeDashoffset: circumference * stats.churn_rate
                                                        }}
                                                    />
                                                </svg>
                                                <div className="gauge-text">
                                                    <span className="gauge-value">{(100 - stats.churn_rate * 100).toFixed(1)}%</span>
                                                    <span className="gauge-label">Health Score</span>
                                                </div>
                                            </div>
                                        </section>
                                    </div>
                                </>
                            ) : (
                                <div className="stat-label">No stats available.</div>
                            )}
                        </div>
                    ) : (
                        <div className="predict-view">
                            <header className="header">
                                <h1>Churn Predictor</h1>
                                <p>Input customer data to assess individual risk</p>
                            </header>

                            <div className="predictor-layout">
                                <section className="card">
                                    <DynamicForm
                                        apiUrl={API_URL}
                                        onFormChange={setForm}
                                        onSubmit={handlePredict}
                                        loading={loading}
                                    />
                                </section>

                                <div className="results-panel">
                                    {result && (
                                        <div className="result-section">
                                            <div className={`result-card ${result.prediction === 1 ? "high" : "low"}`}>
                                                <div className={`status-badge ${result.prediction === 1 ? "status-high" : "status-low"}`}>
                                                    {result.prediction === 1 ? "High Churn Risk" : "Stable Customer"}
                                                </div>

                                                <div className="gauge-container">
                                                    <svg className="gauge-svg" width="160" height="160" viewBox="0 0 180 180">
                                                        <circle className="gauge-bg" cx="90" cy="90" r="80" />
                                                        <circle
                                                            className="gauge-fill"
                                                            cx="90"
                                                            cy="90"
                                                            r="80"
                                                            stroke={result.prediction === 1 ? "var(--danger)" : "var(--success)"}
                                                            style={{
                                                                strokeDasharray: circumference,
                                                                strokeDashoffset: strokeDashoffset
                                                            }}
                                                        />
                                                    </svg>
                                                    <div className="gauge-text">
                                                        <span className="gauge-value">{(result.churn_probability * 100).toFixed(1)}%</span>
                                                        <span className="gauge-label">Probability</span>
                                                    </div>
                                                </div>
                                            </div>

                                            <ExplanationView explanation={explanation} />
                                        </div>
                                    )}

                                    {!result && !loading && (
                                        <div className="empty-state">
                                            <div className="empty-icon">👈</div>
                                            <p>Enter customer details on the left to begin analysis.</p>
                                        </div>
                                    )}

                                    {loading && (
                                        <div className="empty-state">
                                            <div className="loader-ripple"></div>
                                            <p>Crunching the numbers...</p>
                                        </div>
                                    )}
                                </div>
                            </div>
                        </div>
                    )}
                </div>
            </main>
        </div>
    );
}

export default Dashboard;
