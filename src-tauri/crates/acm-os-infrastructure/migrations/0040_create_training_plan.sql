CREATE TABLE training_plan_settings (
    singleton INTEGER PRIMARY KEY CHECK (singleton = 1),
    revision INTEGER NOT NULL CHECK (revision >= 0),
    week TEXT,
    center INTEGER CHECK (center BETWEEN 800 AND 3500),
    target INTEGER NOT NULL CHECK (target BETWEEN 800 AND 3500),
    baseline INTEGER CHECK (baseline BETWEEN 800 AND 3500),
    weekly_limit INTEGER NOT NULL CHECK (weekly_limit BETWEEN 1 AND 35),
    rest_mask INTEGER NOT NULL CHECK (rest_mask BETWEEN 0 AND 126),
    topics TEXT NOT NULL,
    atcoder INTEGER CHECK (atcoder BETWEEN 0 AND 5000),
    luogu INTEGER CHECK (luogu BETWEEN 1 AND 8)
);

CREATE TABLE training_plan_items (
    id INTEGER PRIMARY KEY,
    week TEXT NOT NULL,
    day TEXT NOT NULL,
    position INTEGER NOT NULL CHECK (position >= 0),
    platform TEXT NOT NULL CHECK (platform IN ('codeforces', 'atcoder', 'luogu')),
    problem_key TEXT NOT NULL,
    contest TEXT,
    title TEXT NOT NULL,
    url TEXT NOT NULL,
    difficulty INTEGER NOT NULL CHECK (difficulty BETWEEN 0 AND 5000),
    band TEXT NOT NULL CHECK (band IN ('warmup', 'main', 'challenge', 'platform')),
    focus TEXT,
    status TEXT NOT NULL CHECK (status IN ('queued', 'started', 'accepted', 'skipped', 'replaced')),
    independent INTEGER NOT NULL CHECK (independent IN (0, 1)),
    started_on TEXT,
    UNIQUE (platform, problem_key)
);

INSERT INTO training_plan_settings (singleton, revision, target, weekly_limit, rest_mask, topics)
VALUES (1, 0, 1600, 15, 96, '[]');

UPDATE app_metadata SET schema_generation = 40 WHERE singleton = 1;
