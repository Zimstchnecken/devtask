import pathlib, sqlite3, unittest
MIGRATIONS=pathlib.Path(__file__).parents[1]/'src-tauri/migrations'
class PlannerSchemaTests(unittest.TestCase):
    def setUp(self):
        self.db=sqlite3.connect(':memory:')
        self.db.execute('PRAGMA foreign_keys=ON')
        self.db.executescript((MIGRATIONS/'001_initial.sql').read_text())
        self.db.execute("INSERT INTO projects(id,name) VALUES ('p','Existing project')")
        self.db.execute("INSERT INTO tasks(id,title,project_id) VALUES ('t','Task','p')")
        self.db.executescript((MIGRATIONS/'002_calendar.sql').read_text())
    def tearDown(self): self.db.close()
    def test_migration_preserves_existing_data(self):
        self.assertEqual(self.db.execute("SELECT title,project_id FROM tasks").fetchone(),('Task','p'))
    def test_archive_preserves_link(self):
        self.db.execute("UPDATE projects SET archived=1 WHERE id='p'")
        self.assertEqual(self.db.execute("SELECT project_id FROM tasks").fetchone(),('p',))
    def test_milestone_cascade(self):
        self.db.execute("INSERT INTO goals(id,title,project_id) VALUES ('g','Goal','p')")
        self.db.execute("INSERT INTO milestones(id,goal_id,title) VALUES ('m','g','Milestone')")
        self.db.execute("DELETE FROM goals WHERE id='g'")
        self.assertEqual(self.db.execute("SELECT count(*) FROM milestones").fetchone(),(0,))
    def test_event_end_must_follow_start(self):
        with self.assertRaises(sqlite3.IntegrityError):
            self.db.execute("INSERT INTO calendar_events(id,title,event_date,start_time,end_time) VALUES('e','Event','2026-12-21','10:00','09:00')")
    def test_event_survives_project_deletion(self):
        self.db.execute("INSERT INTO calendar_events(id,title,event_date,start_time,end_time,project_id) VALUES('e','Event','2026-12-21','09:00','10:00','p')")
        self.db.execute("DELETE FROM projects WHERE id='p'")
        self.assertEqual(self.db.execute("SELECT project_id FROM calendar_events").fetchone(),(None,))
if __name__=='__main__': unittest.main()
