"""The shared executable must not inherit optimization settings from Bun."""

import importlib.util
from pathlib import Path
import tempfile
import unittest

SPEC = importlib.util.spec_from_file_location('prepare', Path(__file__).with_name('prepare.py'))
prepare = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(prepare)

# Shortened from Bun 1.5.0, which links with its own LTO outside Cargo. The
# array and the indentation are legal TOML that a text edit could trip over.
MANIFEST = '''[workspace]
members = [
  "md",
  "comparison-worker",
]

[profile.release]
lto = "off"
codegen-units = 1

  [workspace.metadata]
  pairs = [
    ["profile", "release"],
    ["a", "b"]
  ]

# Release with debug information.
[profile.release-profiling]
inherits = "release"
strip = "none"

[profile.release.package.bun_react_compiler]
opt-level = "s"

[profile.release.package."*"]
codegen-units = 16

[profile.release.build-override]
opt-level = 0

[workspace.dependencies]
bun_md = { path = "md" }
'''


def plan(**changes):
    """A Cargo unit graph: the worker, one engine, a build script, and a macro."""
    profile = {
        'name': 'release', 'opt_level': '3', 'lto': 'fat', 'codegen_units': 1, 'panic': 'abort',
        'debuginfo': 'line-tables-only', 'split_debuginfo': 'unpacked', 'codegen_backend': None,
        'debug_assertions': False, 'overflow_checks': False, 'rpath': False, 'incremental': False,
        'strip': {'resolved': 'None'}, 'trim_paths': 'none'}
    build = profile | {'opt_level': '0', 'lto': 'false', 'codegen_units': 16}
    return {'roots': [0], 'units': [
        {'target': {'name': 'worker', 'kind': ['bin']}, 'profile': profile,
         'dependencies': [{'index': 1}, {'index': 2}, {'index': 3}]},
        {'target': {'name': 'engine', 'kind': ['lib']}, 'profile': profile | changes, 'dependencies': []},
        {'target': {'name': 'build-script', 'kind': ['custom-build']}, 'profile': build, 'dependencies': []},
        {'target': {'name': 'macros', 'kind': ['proc-macro']}, 'profile': build, 'dependencies': []},
    ]}


class ReleaseProfileTests(unittest.TestCase):
    def setUp(self):
        directory = tempfile.TemporaryDirectory()
        self.addCleanup(directory.cleanup)
        self.cargo = Path(directory.name) / 'Cargo.toml'
        self.cargo.write_text(MANIFEST)

    def test_harness_profile_replaces_every_profile_from_bun(self):
        with self.assertRaisesRegex(SystemExit, 'unexpected profiles'):
            prepare.optimization(self.cargo)
        prepare.set_release_profile(self.cargo)
        self.assertEqual(prepare.optimization(self.cargo), {
            'opt_level': 3, 'lto': 'fat', 'codegen_units': 1,
            'panic': 'abort', 'debug': 'line-tables-only'})
        before, after = (prepare.tomllib.loads(text) for text in (MANIFEST, self.cargo.read_text()))
        self.assertEqual(after['profile'], {'release': prepare.RELEASE_PROFILE})
        self.assertEqual(after['workspace'], before['workspace'])

    def test_a_package_override_is_rejected(self):
        prepare.set_release_profile(self.cargo)
        for package in ('ox_content_parser', '"*"', '"bun_md@0.0.0"'):
            with self.subTest(package=package):
                text = self.cargo.read_text()
                self.cargo.write_text(f'{text}\n[profile.release.package.{package}]\nopt-level = 0\n')
                with self.assertRaisesRegex(SystemExit, 'unexpected profiles'):
                    prepare.optimization(self.cargo)
                self.cargo.write_text(text)

    def test_profiles_written_another_way_are_not_kept_silently(self):
        self.cargo.write_text('profile.release.lto = "off"\n' + MANIFEST.replace('[profile.release]\nlto = "off"\n', ''))
        with self.assertRaises((SystemExit, prepare.tomllib.TOMLDecodeError)):
            prepare.set_release_profile(self.cargo)

    def test_plan_is_checked_for_every_crate_in_the_executable(self):
        self.assertEqual(prepare.check_cargo_plan(plan()), 2)
        for change in ({'lto': 'false'}, {'lto': 'thin'}, {'opt_level': '0'}, {'codegen_units': 16},
                       {'panic': 'unwind'}, {'debug_assertions': True}, {'codegen_backend': 'cranelift'},
                       {'rustflags': ['-Copt-level=0']}, {'hint_mostly_unused': True},
                       {'trim_paths': 'object'}):
            with self.subTest(change=change), self.assertRaisesRegex(SystemExit, 'would build engine'):
                prepare.check_cargo_plan(plan(**change))


if __name__ == '__main__':
    unittest.main()
