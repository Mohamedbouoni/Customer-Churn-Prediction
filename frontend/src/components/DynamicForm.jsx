import React, { useState, useEffect } from "react";
import axios from "axios";

const DynamicForm = ({ apiUrl, onFormChange, onSubmit, loading }) => {
    const [metadata, setMetadata] = useState(null);
    const [formData, setFormData] = useState({});
    const [error, setError] = useState(null);

    useEffect(() => {
        const fetchMetadata = async () => {
            try {
                const res = await axios.get(`${apiUrl}/metadata`);
                setMetadata(res.data);

                // Initialize form with defaults
                const defaults = {};
                res.data.fields.forEach(field => {
                    defaults[field.name] = field.default !== undefined ? field.default : "";
                });
                setFormData(defaults);
                onFormChange(defaults);
            } catch (err) {
                console.error("Failed to fetch metadata", err);
                setError("Could not load form configuration.");
            }
        };

        fetchMetadata();
    }, [apiUrl]);

    const handleChange = (e) => {
        const { name, value, type } = e.target;
        const finalValue = type === "number" ? (value === "" ? "" : Number(value)) : value;

        const newFormData = { ...formData, [name]: finalValue };
        setFormData(newFormData);
        onFormChange(newFormData);
    };

    if (error) return <div className="error-message">{error}</div>;
    if (!metadata) return <div className="loading-spinner">Loading configuration...</div>;

    return (
        <div className="dynamic-form">
            <div className="field-group">
                {metadata.fields.map((field) => (
                    <div key={field.name} className="field">
                        <label>
                            {field.label}
                            {field.description && (
                                <span className="tooltip-icon" title={field.description}> ⓘ</span>
                            )}
                        </label>

                        {field.type === "select" ? (
                            <select
                                name={field.name}
                                value={formData[field.name]}
                                onChange={handleChange}
                            >
                                {field.options.map((option) => (
                                    <option key={option} value={option}>
                                        {option}
                                    </option>
                                ))}
                            </select>
                        ) : (
                            <input
                                type={field.type}
                                name={field.name}
                                value={formData[field.name]}
                                onChange={handleChange}
                                min={field.min}
                                max={field.max}
                                placeholder={`e.g. ${field.default}`}
                            />
                        )}
                    </div>
                ))}
            </div>

            <button
                className="primary-btn"
                onClick={() => onSubmit(formData)}
                disabled={loading}
            >
                {loading ? "Analyzing..." : "Analyze Customer"}
            </button>
        </div>
    );
};

export default DynamicForm;
