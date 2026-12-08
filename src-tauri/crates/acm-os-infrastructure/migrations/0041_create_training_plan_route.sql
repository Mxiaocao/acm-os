CREATE TABLE training_plan_route (
    singleton INTEGER PRIMARY KEY CHECK (singleton = 1),
    baseline INTEGER NOT NULL CHECK (baseline BETWEEN 800 AND 3500),
    starts_week TEXT NOT NULL,
    stage INTEGER NOT NULL CHECK (stage BETWEEN 0 AND 5)
);

ALTER TABLE training_plan_items RENAME TO training_plan_items_v40;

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
    band TEXT NOT NULL CHECK (band IN ('warmup', 'main', 'advance', 'challenge', 'platform')),
    focus TEXT,
    status TEXT NOT NULL CHECK (status IN ('queued', 'started', 'accepted', 'skipped', 'replaced')),
    independent INTEGER NOT NULL CHECK (independent IN (0, 1)),
    started_on TEXT,
    direction TEXT CHECK (direction IN ('basics', 'structures', 'graphs', 'dynamic', 'math', 'strings', 'search', 'greedy')),
    UNIQUE (platform, problem_key)
);

INSERT INTO training_plan_items SELECT *, NULL FROM training_plan_items_v40;

DROP TABLE training_plan_items_v40;

UPDATE app_metadata SET schema_generation = 41 WHERE singleton = 1;
