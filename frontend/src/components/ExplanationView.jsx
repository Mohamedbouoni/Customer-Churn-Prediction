import React from "react";

const ExplanationView = ({ explanation }) => {
    if (!explanation || !explanation.contributions) return null;

    const maxAbs = Math.max(...explanation.contributions.map(c => c.abs_value));

    return (
        <div className="explanation-view section-card">
            <div className="section-header">
                <h3>Prediction Factors</h3>
                <span className="base-value-chip">Baseline: {(explanation.base_value * 100).toFixed(1)}%</span>
            </div>

            <p className="explanation-text">
                Feature impact on this specific prediction.
                <span className="impact-pos"> Red increases risk</span>,
                <span className="impact-neg"> Green decreases risk</span>.
            </p>

            <div className="contribution-list">
                {explanation.contributions.map((c, i) => (
                    <div key={i} className="contribution-item">
                        <div className="contribution-meta">
                            <span className="feature-name">{c.feature}</span>
                            <span className={`feature-value ${c.value >= 0 ? "pos" : "neg"}`}>
                                {c.value >= 0 ? "+" : ""}{(c.value * 100).toFixed(1)}%
                            </span>
                        </div>
                        <div className="contribution-bar-container">
                            <div
                                className={`contribution-bar ${c.value >= 0 ? "pos" : "neg"}`}
                                style={{
                                    width: `${(c.abs_value / maxAbs) * 100}%`,
                                    marginLeft: c.value < 0 ? 'auto' : '0',
                                    marginRight: c.value >= 0 ? 'auto' : '0'
                                }}
                            />
                        </div>
                    </div>
                ))}
            </div>
        </div>
    );
};

export default ExplanationView;
