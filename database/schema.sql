CREATE DATABASE IF NOT EXISTS future_portfolio
  CHARACTER SET utf8mb4 COLLATE utf8mb4_unicode_ci;
USE future_portfolio;

CREATE TABLE IF NOT EXISTS inquiries (
  id BIGINT UNSIGNED AUTO_INCREMENT PRIMARY KEY,
  created_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
  name VARCHAR(80) NOT NULL,
  email VARCHAR(254) NOT NULL,
  message TEXT NOT NULL,
  consent BOOLEAN NOT NULL CHECK (consent = TRUE),
  INDEX by_email (email, created_at),
  INDEX by_time (created_at)
) ENGINE=InnoDB;

-- Serialize the count and insert across all app instances in one transaction.
CREATE TABLE IF NOT EXISTS submission_guard (
  id TINYINT UNSIGNED PRIMARY KEY
) ENGINE=InnoDB;
INSERT IGNORE INTO submission_guard (id) VALUES (1);

-- The application has EXECUTE on this routine only. It never needs inbox read access.
DELIMITER //
CREATE PROCEDURE IF NOT EXISTS submit_inquiry(
  IN sender_name VARCHAR(80), IN sender_email VARCHAR(254), IN body_text TEXT
)
SQL SECURITY DEFINER
MODIFIES SQL DATA
BEGIN
  DECLARE guard_id TINYINT;
  SELECT id INTO guard_id FROM submission_guard WHERE id = 1 FOR UPDATE;
  IF guard_id IS NULL THEN
    SIGNAL SQLSTATE '45000' SET MESSAGE_TEXT = 'Submission guard unavailable';
  END IF;
  IF (SELECT COUNT(*) FROM inquiries WHERE email = sender_email
      AND created_at > NOW() - INTERVAL 10 MINUTE) >= 3
    OR (SELECT COUNT(*) FROM inquiries WHERE created_at > NOW() - INTERVAL 1 MINUTE) >= 60
    OR EXISTS (SELECT 1 FROM inquiries WHERE email = sender_email AND message = body_text
      AND created_at > NOW() - INTERVAL 1 MINUTE)
  THEN
    SELECT 0 AS accepted;
  ELSE
    INSERT INTO inquiries(name, email, message, consent)
    VALUES (sender_name, sender_email, body_text, TRUE);
    SELECT 1 AS accepted;
  END IF;
END//
DELIMITER ;
