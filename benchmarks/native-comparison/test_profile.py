"""The shared executable must not inherit optimization settings from Bun."""

import importlib.util
from pathlib import Path
import tempfile
import unittest

SPEC = importlib.util.spec_from_file_location('prepare', Path(__file__).with_name('prepare.py'))
prepare = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(prepare)

# Shortened from Bun 1.5.0, which links with its own LTO outside Cargo.
MANIFEST = '''[workspace]
members = ["md", "comparison-worker"]

[profile.release]
lto = "off"
codegen-units = 1

# Release with debug information.
[profile.release-profiling]
inherits = "release"
strip = "none"

[profile.release.package.bun_react_compiler]
opt-level = "s"
'''


class ReleaseProfileTests(unittest.TestCase):
    def setUp(self):
        directory = tempfile.TemporaryDirectory()
        self.addCleanup(directory.cleanup)
        self.cargo = Path(directory.name) / 'Cargo.toml'
        for member, name in (('md', 'bun_md'), ('comparison-worker', 'native-comparison-worker')):
            path = self.cargo.parent / member / 'Cargo.toml'
            path.parent.mkdir()
            path.write_text(f'[package]\nname = "{name}"\n')
        self.cargo.write_text(MANIFEST)

    def test_harness_profile_replaces_the_one_from_bun(self):
        with self.assertRaisesRegex(SystemExit, 'unexpected release profile'):
            prepare.optimization(self.cargo)
        prepare.set_release_profile(self.cargo)
        self.assertEqual(prepare.optimization(self.cargo), {
            'opt_level': 3, 'lto': 'fat', 'codegen_units': 1,
            'panic': 'abort', 'debug': 'line-tables-only'})
        profiles = prepare.tomllib.loads(self.cargo.read_text())['profile']
        self.assertEqual(profiles['release-profiling'], {'inherits': 'release', 'strip': 'none'})

    def test_profile_of_a_measured_crate_is_rejected(self):
        prepare.set_release_profile(self.cargo)
        self.cargo.write_text(self.cargo.read_text().replace('bun_react_compiler', 'bun_md'))
        with self.assertRaisesRegex(SystemExit, 'bun_md'):
            prepare.optimization(self.cargo)


if __name__ == '__main__':
    unittest.main()
