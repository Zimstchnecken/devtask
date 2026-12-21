import pathlib, sqlite3, unittest
SQL = (pathlib.Path(__file__).parents[1] / 'src-tauri/migrations/001_initial.sql').read_text()
class SchemaTests(unittest.TestCase):
    def setUp(self):
        self.db = sqlite3.connect(':memory:')
        self.db.execute('PRAGMA foreign_keys = ON')
        self.db.executescript(SQL)
    def tearDown(self): self.db.close()
    def test_entities(self):
        names = {r[0] for r in self.db.execute("SELECT name FROM sqlite_master WHERE type='table'")}
        self.assertEqual(names, {'projects','tasks','tags','task_tags','goals','milestones','notes','focus_sessions','app_settings'})
    def test_invalid_task(self):
        with self.assertRaises(sqlite3.IntegrityError):
            self.db.execute("INSERT INTO tasks(id,title,status) VALUES ('1','Task','bad')")
    def test_project_deletion_preserves_task(self):
        self.db.execute("INSERT INTO projects(id,name) VALUES ('p','Project')")
        self.db.execute("INSERT INTO tasks(id,title,project_id) VALUES ('t','Task','p')")
        self.db.execute("DELETE FROM projects WHERE id='p'")
        self.assertEqual(self.db.execute("SELECT project_id FROM tasks WHERE id='t'").fetchone(), (None,))
    def test_tag_cascade(self):
        self.db.execute("INSERT INTO tasks(id,title) VALUES ('t','Task')")
        self.db.execute("INSERT INTO tags(id,name) VALUES ('tag','Work')")
        self.db.execute("INSERT INTO task_tags VALUES ('t','tag')")
        self.db.execute("DELETE FROM tasks WHERE id='t'")
        self.assertEqual(self.db.execute("SELECT COUNT(*) FROM task_tags").fetchone(), (0,))
if __name__ == '__main__': unittest.main()
