CREATE TABLE oj_accounts (
    platform TEXT NOT NULL PRIMARY KEY CHECK (platform IN ('codeforces', 'atcoder', 'luogu')),
    handle TEXT NOT NULL CHECK (length(handle) BETWEEN 1 AND 32),
    rating INTEGER CHECK (rating BETWEEN 0 AND 65535),
    cursor INTEGER NOT NULL CHECK (cursor >= 0),
    complete INTEGER NOT NULL CHECK (complete IN (0, 1)),
    synced_at TEXT NOT NULL,
    revision TEXT NOT NULL
);

CREATE TABLE oj_accepted_problems (
    platform TEXT NOT NULL REFERENCES oj_accounts(platform) ON DELETE CASCADE,
    problem_key TEXT NOT NULL CHECK (length(problem_key) BETWEEN 1 AND 100),
    PRIMARY KEY (platform, problem_key)
);

UPDATE app_metadata SET schema_generation = 39 WHERE singleton = 1;
