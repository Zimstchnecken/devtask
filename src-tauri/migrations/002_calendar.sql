CREATE TABLE calendar_events (
    id TEXT PRIMARY KEY NOT NULL,
    title TEXT NOT NULL CHECK(length(trim(title)) > 0),
    event_date TEXT NOT NULL CHECK(length(event_date)=10),
    start_time TEXT NOT NULL CHECK(length(start_time)=5),
    end_time TEXT NOT NULL CHECK(length(end_time)=5 AND end_time>start_time),
    project_id TEXT REFERENCES projects(id) ON DELETE SET NULL,
    details TEXT NOT NULL DEFAULT '',
    created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP
);
CREATE INDEX calendar_events_date_idx ON calendar_events(event_date,start_time);
