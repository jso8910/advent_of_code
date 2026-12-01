import importlib.util
import json
from pathlib import Path
import shutil
import subprocess
import tempfile
import unittest


HELPER = Path(__file__).with_name("link-projects.py")
spec = importlib.util.spec_from_file_location("link_projects", HELPER)
link_projects = importlib.util.module_from_spec(spec)
spec.loader.exec_module(link_projects)


class SettingsTests(unittest.TestCase):
    def test_jsonc_settings_and_comments_are_preserved(self):
        for text in (
            '{}\n',
            '{"editor.fontSize": 16}',
            '{"editor.fontSize": 16,}',
            '{\n    // keep this comment\n    "editor.fontSize": 16,\n}\n',
            '{"rust-analyzer.linkedProjects": []}',
            '{"rust-analyzer.linkedProjects": [ /* keep */ ]}',
            '{"rust-analyzer.linkedProjects": ["other/Cargo.toml"]}',
            '{"rust-analyzer.linkedProjects": ["other/Cargo.toml",]}',
            '{"rust-analyzer.linkedProjects": [{"crates": []},]}',
            '{\n "rust-analyzer.linkedProjects": [\n  "other/Cargo.toml" // keep\n ]\n}',
            '{"note": "https://host/[,]}/*string*/", "nested": {"values": [1,2,],},}',
            '{\r\n    "editor.fontSize": 16,\r\n}\r\n',
        ):
            with self.subTest(text=text):
                original, _ = link_projects.parse_settings(text)
                updated, added = link_projects.update_settings(
                    text, Path("/repo"), ["2025/Cargo.toml", "2026/Cargo.toml"]
                )
                settings, _ = link_projects.parse_settings(updated)
                self.assertEqual(added, ["2025/Cargo.toml", "2026/Cargo.toml"])
                expected = {**original, link_projects.KEY: original.get(link_projects.KEY, []) + added}
                self.assertEqual(settings, expected)
                if "// keep" in text:
                    self.assertIn("// keep", updated)
                if "/* keep */" in text:
                    self.assertIn("/* keep */", updated)
                again, added = link_projects.update_settings(
                    updated, Path("/repo"), ["2025/Cargo.toml", "2026/Cargo.toml"]
                )
                self.assertEqual(again, updated)
                self.assertEqual(added, [])

    def test_equivalent_paths_do_not_duplicate_links(self):
        text = json.dumps({link_projects.KEY: ["./2025/Cargo.toml", "/repo/2026/Cargo.toml"]})
        updated, added = link_projects.update_settings(
            text, Path("/repo"), ["2025/Cargo.toml", "2026/Cargo.toml", "2030/Cargo.toml"]
        )
        self.assertEqual(added, ["2030/Cargo.toml"])
        self.assertEqual(json.loads(updated)[link_projects.KEY][:2], json.loads(text)[link_projects.KEY])

    def test_invalid_settings_fail_without_overwriting(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            (root / "2025").mkdir()
            (root / "2025/Cargo.toml").touch()
            settings = root / ".vscode/settings.json"
            settings.parent.mkdir()
            for text in ('{broken', '[]', '{"rust-analyzer.linkedProjects": "wrong"}'):
                settings.write_text(text)
                result = subprocess.run(["python3", str(HELPER), str(root)], capture_output=True)
                self.assertNotEqual(result.returncode, 0)
                self.assertEqual(settings.read_text(), text)

    def test_cli_registers_all_years_and_preserves_file_on_rerun(self):
        with tempfile.TemporaryDirectory(prefix="aoc settings ") as directory:
            root = Path(directory)
            for year in ("2025", "2030"):
                (root / year).mkdir()
                (root / year / "Cargo.toml").touch()
            (root / "2024").mkdir()  # A Python year is not a Rust project.
            subprocess.run(["python3", str(HELPER), str(root)], check=True, capture_output=True)
            settings = root / ".vscode/settings.json"
            self.assertEqual(json.loads(settings.read_text())[link_projects.KEY], ["2025/Cargo.toml", "2030/Cargo.toml"])
            before = (settings.read_bytes(), settings.stat().st_mtime_ns)
            subprocess.run(["python3", str(HELPER), str(root)], check=True, capture_output=True)
            self.assertEqual(before, (settings.read_bytes(), settings.stat().st_mtime_ns))

    def test_year_setup_registers_new_and_existing_projects(self):
        script = HELPER.parent.parent / "new-year.sh"
        with tempfile.TemporaryDirectory(prefix="aoc year setup ") as directory:
            root = Path(directory)
            shutil.copy2(script, root / "new-year.sh")
            shutil.copytree(HELPER.parent, root / "templates")
            (root / "2025").mkdir()
            (root / "2025/Cargo.toml").write_text("# Existing project\n")
            for year in ("2030", "2023", "2030"):
                subprocess.run(["bash", str(root / "new-year.sh"), year], cwd="/tmp", check=True, capture_output=True)
            settings = json.loads((root / ".vscode/settings.json").read_text())
            self.assertEqual(settings[link_projects.KEY], ["2025/Cargo.toml", "2030/Cargo.toml", "2023/Cargo.toml"])
            self.assertEqual((root / "2025/Cargo.toml").read_text(), "# Existing project\n")
            self.assertTrue((root / "2030/new-day.sh").exists())


if __name__ == "__main__":
    unittest.main()
