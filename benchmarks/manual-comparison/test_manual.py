"""Exercise publication calculations with retained evidence and CLI rejection paths."""
import gzip
import importlib.util
import json
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import unittest

import cli


class ManualTests(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory(prefix='ferromark manual ')
        self.addCleanup(self.temp.cleanup)
        self.folder = Path(self.temp.name) / 'evidence'
        self.folder.mkdir()
        self.suite = {'schema': 2, **cli.platform_details('Darwin', 'arm64'), 'revision': '290801961e2433d29d5a32ddb78c8384a0fcd336',
                      'machine': 'Test host: retained measurements, not a new run',
                      'host_platform': 'macOS-27.0-arm64-arm-64bit',
                      'addon_file': 'ferromark.darwin-arm64.node', 'addon_sha256': 'unused', 'node': 'v24.21.0', 'corpus_sha256': cli.native.sha(cli.CORPUS)}
        cli.write(self.folder / 'suite.json', self.suite)

    def test_publisher_can_load_the_manual_cli_with_its_runner_validator(self):
        result = subprocess.run([sys.executable, '-c',
                                 "import sys; sys.path.insert(0, 'benchmarks/markdown-ecosystem'); import publish_values; publish_values.manual_workflow()"],
                                cwd=cli.REPO, capture_output=True, text=True)
        self.assertEqual(result.returncode, 0, result.stderr)

    def retained_matrix(self):
        # Copy real archived data. These heterogeneous historical runs are used
        # only to test calculations/coverage, never to claim one measured suite.
        report = cli.REPO / 'docs/reports/2026-09-30-ecosystem-platforms'
        for track, engine in cli.HISTORICAL_PAIRS:
            platform = 'macos-arm64' if engine in ('comrak', 'cmark', 'cmark-gfm') else 'linux-x86-64'
            source = report / platform / (track + '-' + engine)
            shutil.copytree(source, self.folder / (track + '-' + engine))
        shutil.copytree(cli.REPO / 'docs/reports/2026-09-24-native-macos-arm64', self.folder / 'native')

    def test_archived_hardware_is_checked_against_the_profile_it_was_measured_under(self):
        # Measured on an M4 Pro, which today's profile no longer accepts for new runs.
        archive = cli.REPO / 'docs/reports/2026-10-01-blacksmith-macos-arm64'
        suite = cli.read(archive, 'suite')
        cli.verify_runner(archive, suite)
        with self.assertRaises(ValueError):
            cli.runner_context.validate(suite['runner_context'])
        suite['runner_context']['observed']['cpu'] = cli.runner_context.PROFILES['macos-arm64']['cpu']
        with self.assertRaises(ValueError):
            cli.verify_runner(archive, suite)

    def test_archive_cannot_bring_its_own_hardware_rules(self):
        shutil.copy(cli.REPO / 'docs/reports/2026-10-01-blacksmith-macos-arm64/suite.json', self.folder)
        marker = self.folder / 'executed'
        (self.folder / 'runner-context.py').write_text(f'open({str(marker)!r}, "w")\ndef validate(context): pass\n')
        with self.assertRaisesRegex(ValueError, 'differs from its measured revision'):
            cli.verify_evidence(self.folder)
        # Publishers import the module instead of running main(), which rejects optimized Python.
        script = 'import sys; from pathlib import Path; import cli; cli.{}'
        for call, message in (('verify_evidence(Path(sys.argv[1]))', 'run Python without -O'),
                              ('verify_runner(Path(sys.argv[1]), cli.read(Path(sys.argv[1]), "suite"))',
                               'differs from its measured revision')):
            result = subprocess.run([sys.executable, '-O', '-c', script.format(call), str(self.folder)],
                                    cwd=Path(cli.__file__).parent, capture_output=True, text=True)
            self.assertNotEqual(result.returncode, 0)
            self.assertIn(message, result.stderr)
        self.assertFalse(marker.exists())

    def test_all_fourteen_values_are_derived_and_native_direction_is_correct(self):
        self.retained_matrix()
        values = cli.figures(self.folder, 'docs/reports/test')
        self.assertEqual(len(values), 14)
        self.assertNotIn('Goldmark', cli.platform_content(values))
        self.assertNotIn('Rotating-document controls', cli.platform_content(values))
        self.assertEqual({v['runtime'] for v in values}, {'Native', 'Node.js'})
        self.assertEqual({v['platform'] for v in values}, {'macos-arm64'})
        self.assertNotIn('v1', {v['id'] for v in values})
        original = json.loads((cli.REPO / 'homepage/app/data/native-benchmarks.json').read_text())['platforms'][0]
        expected = {v['id']: v for v in original['figures']}
        for value in values:
            if value['id'] in cli.LEGACY:
                self.assertEqual(round(value['fresh'], 2), expected[value['id']]['fresh'])
                self.assertEqual(round(value['reuse'], 2), expected[value['id']]['reuse'])
                self.assertEqual(value['documents'], expected[value['id']]['documents'])
        markdown = next(v for v in values if v['id'] == 'markdown-rs')
        result = cli.read(self.folder / 'native-markdown-rs', 'summary')
        self.assertEqual(markdown['fresh'], result['v2_relative_throughput']['fresh'])

    def test_mixed_historical_runs_are_not_a_publishable_suite(self):
        self.retained_matrix()
        cli.checksums(self.folder)
        with self.assertRaises(AssertionError):
            cli.publish(self.folder.parent, '2099-01-01-test', check=True)

    def test_missing_project_cannot_produce_values(self):
        self.retained_matrix()
        shutil.rmtree(self.folder / 'node-marked')
        with self.assertRaises(FileNotFoundError):
            cli.figures(self.folder, 'docs/reports/test')

    def test_new_committed_core_requires_complete_source_proof(self):
        source = cli.REPO / 'docs/reports/2026-09-30-ecosystem-platforms/linux-x86-64/node-marked'
        shutil.copytree(source, self.folder / 'pair')
        pair = self.folder / 'pair'
        config, _ = cli.eco_archive.validate(pair, self.suite['revision'])
        config['local_source_sha256'] = {}
        cli.write(pair / 'run.json', config)
        with self.assertRaises(AssertionError):
            cli.eco_archive.validate(pair, self.suite['revision'])

    def test_false_summary_is_rejected_from_compressed_real_evidence(self):
        source = cli.REPO / 'docs/reports/2026-09-30-ecosystem-platforms/macos-arm64/native-cmark'
        shutil.copytree(source, self.folder / 'pair')
        pair = self.folder / 'pair'
        cli.eco_archive.validate(pair)
        summary = cli.read(pair, 'summary')
        summary['v2_relative_throughput']['fresh'] *= 2
        cli.write(pair / 'summary.json', summary)
        with self.assertRaises(AssertionError):
            cli.eco_archive.validate(pair)

    def test_shortened_windows_are_rejected_even_with_updated_file_hashes(self):
        source = cli.REPO / 'docs/reports/2026-09-30-ecosystem-platforms/macos-arm64/native-cmark'
        shutil.copytree(source, self.folder / 'pair')
        pair = self.folder / 'pair'
        rows = cli.read(pair, 'samples')
        rows[0]['v2']['elapsed_ns'] = 1
        (pair / 'samples.json.gz').write_bytes(gzip.compress(json.dumps(rows).encode(), mtime=0))
        cli.checksums(pair)
        cli.checksums(pair, check=True)
        with self.assertRaises(AssertionError):
            cli.eco_archive.validate(pair)

    def test_historical_evidence_cannot_be_relabelled_as_balanced(self):
        source = cli.REPO / 'docs/reports/2026-09-30-ecosystem-platforms/macos-arm64/native-cmark'
        shutil.copytree(source, self.folder / 'pair')
        pair = self.folder / 'pair'
        cli.eco_archive.validate(pair)
        config = cli.read(pair, 'run')
        config['timing_profile'] = 'balanced'
        cli.write(pair / 'run.json', config)
        cli.checksums(pair)
        cli.checksums(pair, check=True)
        with self.assertRaisesRegex(AssertionError, 'historical campaigns require standard timing'):
            cli.eco_archive.validate(pair)

    def test_generated_description_uses_recorded_sampling_instead_of_standard_text(self):
        self.retained_matrix()
        values = cli.figures(self.folder, 'docs/reports/test')
        # Presentation contract only; heterogeneous archived fixtures cannot be published.
        values = [value | {'scoringScope': 'all-documents', 'timingProfile': 'balanced',
                           'sampling': dict(rounds=3, samples=3, window_ms=10, warmup_ms=30)} for value in values]
        description = cli.platform_content(values)
        self.assertIn('**balanced**', description)
        self.assertIn('3 alternating 10 ms windows and 30 ms warmup', description)
        self.assertNotIn('six alternating 40 ms', description)

    def test_checksum_drift_and_path_escape_are_rejected(self):
        cli.checksums(self.folder)
        (self.folder / 'new.txt').write_text('unretained change')
        with self.assertRaises(AssertionError):
            cli.checksums(self.folder, check=True)
        for name in ('../escape', '/tmp/report', '2026-10-01-../../escape', 'undated'):
            with self.assertRaises(AssertionError):
                cli.report_path(name)

    def test_only_measured_platform_values_are_replaced(self):
        self.retained_matrix()
        values = cli.figures(self.folder, 'docs/reports/test')
        publisher = cli.load('test_publisher', cli.ECO / 'publish_values.py')
        # Check the real keyed replacement rule without constructing a false
        # publishable report. Publication validity has its own rejection cases.
        historical = publisher.figures()
        for system, architecture in [('Darwin', 'arm64'), ('Darwin', 'x86_64'), ('Linux', 'x86_64'), ('Linux', 'aarch64')]:
            details = cli.platform_details(system, architecture)
            cli.write(self.folder / 'suite.json', {**self.suite, **details})
            values = cli.figures(self.folder, 'docs/reports/test')
            combined = publisher.merge_figures(historical, values)
            key = details['platform']
            self.assertEqual([v for v in combined if v['platform'] != key],
                             [v for v in historical if v['platform'] != key])
            self.assertEqual(len([v for v in combined if v['platform'] == key]), 14)
            self.assertEqual(len({(v['platform'], v['id']) for v in combined}), len(combined))

    def test_new_campaign_scope_is_committed_and_cannot_downgrade_to_fourteen(self):
        revision = '43693790c059093e048f34adaabe25454814945a'
        data = cli.committed(revision, 'benchmarks/markdown-ecosystem/comparisons.json')
        suite = {**self.suite, 'schema': 3, 'revision': revision,
                 'comparisons_sha256': cli.hashlib.sha256(data).hexdigest()}
        self.assertEqual(len(cli.suite_projects(suite)), 22)
        self.assertEqual(set(cli.suite_pairs(suite)), {(p['track'], p['id']) for p in json.loads(data) if p['lane'] == 'pair'})
        with self.assertRaises(AssertionError):
            cli.suite_projects({**suite, 'comparisons_sha256': '0' * 64})
        with self.assertRaises(AssertionError):
            cli.suite_pairs({**suite, 'schema': 2})

    def test_selected_scope_keeps_optional_adapters_out_of_required_coverage(self):
        from unittest.mock import patch
        data = (cli.ECO / 'comparisons.json').read_bytes()
        suite = {**self.suite, 'schema': 4, 'comparison_scope': 'main',
                 'comparisons_sha256': cli.hashlib.sha256(data).hexdigest()}
        with patch.object(cli, 'committed', return_value=data):
            self.assertEqual(len(cli.suite_projects(suite)), 20)
            self.assertEqual(set(cli.suite_pairs(suite)), set(cli.PAIRS))
            self.assertEqual(len(cli.suite_projects({**suite, 'comparison_scope': 'extended'})), 23)
            for bad in ({**suite, 'schema': 3}, {**suite, 'comparison_scope': 'unknown'},
                        {key: value for key, value in suite.items() if key != 'comparison_scope'}):
                with self.assertRaises(AssertionError):
                    cli.suite_projects(bad)

    def test_full_corpus_policy_cannot_be_omitted_or_downgraded(self):
        from types import SimpleNamespace
        from unittest.mock import patch
        inventory = (cli.ECO / 'comparisons.json').read_bytes()
        policy = (cli.ECO / 'scoring-policy.json').read_bytes()
        suite = {**self.suite, 'schema': 5, 'comparison_scope': 'main', 'timing_profile': 'balanced',
                 'scoring_scope': 'all-documents', 'comparisons_sha256': cli.hashlib.sha256(inventory).hexdigest(),
                 'scoring_policy_sha256': cli.hashlib.sha256(policy).hexdigest()}
        def committed(revision, path):
            return policy if path.endswith('scoring-policy.json') else inventory
        with patch.object(cli.subprocess, 'run', return_value=SimpleNamespace(returncode=0)), patch.object(cli, 'committed', side_effect=committed):
            self.assertEqual(len(cli.suite_projects(suite)), 20)
            for bad in ({**suite, 'schema': 4}, {**suite, 'scoring_scope': 'equivalent-only'},
                        {**suite, 'scoring_policy_sha256': '0' * 64},
                        {key: value for key, value in suite.items() if key != 'scoring_scope'},
                        {key: value for key, value in suite.items() if key != 'timing_profile'}):
                with self.assertRaises((AssertionError, KeyError)):
                    cli.suite_projects(bad)

    def test_full_corpus_figures_use_all_native_documents_and_describe_agreement(self):
        from unittest.mock import patch
        self.retained_matrix()
        # Recalculate retained samples as a test fixture, not a new publishable campaign.
        historical_catalog = cli.suite_projects(self.suite)
        for track, engine in cli.HISTORICAL_PAIRS:
            pair = self.folder / (track + '-' + engine)
            summary = cli.read(pair, 'summary')
            outputs, rows = cli.read(pair, 'verification'), cli.read(pair, 'samples')
            summary['scored_documents'] = 57
            summary['v2_relative_throughput'] = {mode: cli.ecosystem.aggregate(rows, set(outputs), mode, engine) for mode in cli.native.MODES}
            cli.write(pair / 'summary.json', summary)
        cli.write(self.folder / 'suite.json', {**self.suite, 'schema': 5})
        with patch.object(cli, 'suite_projects', return_value=historical_catalog), patch.object(cli, 'suite_pairs', return_value=cli.HISTORICAL_PAIRS):
            values = cli.figures(self.folder, 'docs/reports/test')
        outputs = cli.read(self.folder / 'native', 'verification')
        summary = cli.read(self.folder / 'native', 'summary')
        for value in values:
            self.assertEqual(value['documents'], 57)
            self.assertEqual(value['scoringScope'], 'all-documents')
            self.assertEqual(value['overviewReport'], 'docs/reports/test')
            if value['id'] in cli.LEGACY:
                expected = cli.native_archive.tables.aggregate(summary, set(outputs), 'fresh')[value['id']]
                self.assertAlmostEqual(value['fresh'], 1 / expected)
                self.assertEqual(value['agreeingDocuments'], sum(item['versus_v2'][value['id']] in ('exact', 'serialization-equivalent') for item in outputs.values()))
        text = cli.platform_content(values)
        self.assertIn('Timed documents', text)
        self.assertIn('not a scoring filter', text)
        self.assertIn('*', text)

    def test_platform_aliases_and_addon_libraries(self):
        for system, slug in [('Darwin', 'macos'), ('Linux', 'linux')]:
            for architecture in ('x64', 'AMD64', 'x86_64', 'x86-64'):
                self.assertEqual(cli.platform_details(system, architecture)['platform'], slug + '-x86-64')
            for architecture in ('arm64', 'aarch64'):
                self.assertEqual(cli.platform_details(system, architecture)['platform'], slug + '-arm64')
        self.assertEqual(cli.addon_library('Darwin'), 'libferromark_node.dylib')
        self.assertEqual(cli.addon_library('Linux'), 'libferromark_node.so')
        with self.assertRaises(ValueError):
            cli.platform_details('Windows', 'x64')
        with self.assertRaises(ValueError):
            cli.platform_details('Linux', 'riscv64')

    def test_recorded_platform_checks_allow_import_on_another_host(self):
        for slug, system, architecture in [('macos-arm64', 'Darwin', 'arm64'), ('linux-x86-64', 'Linux', 'x86_64')]:
            directory = cli.REPO / ('docs/reports/2026-09-24-native-' + slug)
            config, build = cli.read(directory, 'run'), cli.read(directory, 'build')
            suite = {**cli.platform_details(system, architecture), 'host_platform': config['host_before']['platform']}
            self.assertEqual(cli.verify_platform(suite, config, build)['platform'], slug)
            other = {**suite, **cli.platform_details(system, 'x86_64' if architecture == 'arm64' else 'arm64')}
            with self.assertRaises(AssertionError):
                cli.verify_platform(other, config, build)
            with self.assertRaises(AssertionError):
                cli.verify_platform({**suite, 'host_platform': 'another host platform'}, config, build)

    def test_report_selection_preserves_other_platforms(self):
        initial = {'reports': {'macos-arm64': '2026-10-01-arm', 'linux-x86-64': '2026-10-01-linux'}}
        selected = cli.select_report(initial, 'linux-x86-64', '2026-10-02-linux')
        selected = cli.select_report(selected, 'macos-x86-64', '2026-10-03-intel')
        self.assertEqual(selected['reports']['macos-arm64'], initial['reports']['macos-arm64'])
        self.assertEqual(selected['reports']['linux-x86-64'], '2026-10-02-linux')
        self.assertEqual(selected['reports']['macos-x86-64'], '2026-10-03-intel')
        self.assertEqual(initial['reports']['linux-x86-64'], '2026-10-01-linux')

    def test_cli_help_and_invalid_cooldown_have_no_filesystem_effect(self):
        command = [sys.executable, str(Path(cli.__file__))]
        result = subprocess.run([*command, '--help'], capture_output=True, text=True)
        self.assertEqual(result.returncode, 0)
        self.assertIn('publish', result.stdout)
        destination = Path(self.temp.name) / 'must not exist'
        result = subprocess.run([*command, 'run', str(destination), '--cooldown-seconds', '-1'], capture_output=True, text=True)
        self.assertEqual(result.returncode, 2)
        self.assertFalse(destination.exists())


if __name__ == '__main__':
    unittest.main()
