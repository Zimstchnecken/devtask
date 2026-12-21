# Data and privacy
Each installation stores its own SQLite data in the platform's app-local data directory. No hosted backend, user account, telemetry or cloud sync is needed for core use. No real user records, database files, credentials or signing keys should enter Git.

Schema migrations must be versioned. Enable and test foreign-key enforcement on every database connection; use transactions for multi-record operations. Build backup/restore using a consistent SQLite snapshot, validate the source schema and integrity before restore, and provide recovery from an interrupted restore. Backups may contain sensitive notes and should remain user-controlled. No cross-device synchronization or encryption-at-rest guarantee has been implemented.
