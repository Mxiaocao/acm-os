DROP TABLE training_plan_items;
DROP TABLE training_plan_route;
DROP TABLE training_plan_settings;

UPDATE app_metadata SET schema_generation = 42 WHERE singleton = 1;
