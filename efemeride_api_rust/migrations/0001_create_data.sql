CREATE TABLE IF NOT EXISTS efemeride(
    id INT AUTO_INCREMENT PRIMARY KEY,
    date DATE,
    text VARCHAR(1000)
);

INSERT INTO efemeride (date,text) VALUES
('2025-01-01','Resultado inicial');