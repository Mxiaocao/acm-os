ALTER TABLE contests
    ADD COLUMN archive_year_id INTEGER REFERENCES contest_years(id) ON DELETE RESTRICT;

INSERT INTO contest_years (value)
SELECT DISTINCT CAST(strftime('%Y', starts_at_utc) AS INTEGER)
FROM contests
WHERE CAST(strftime('%Y', starts_at_utc) AS INTEGER) > 0
ON CONFLICT (value) DO NOTHING;

UPDATE contests
SET archive_year_id = (
    SELECT MIN(placement.year_id)
    FROM contest_placements placement
    WHERE placement.contest_id = contests.id
    HAVING COUNT(DISTINCT placement.year_id) = 1
);

UPDATE app_metadata SET schema_generation = 43 WHERE singleton = 1;
