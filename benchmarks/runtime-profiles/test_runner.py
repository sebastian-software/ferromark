"""Guard the study against inactive probes and misleading pair aggregation."""

import importlib.util
from pathlib import Path
import re
import unittest

HERE = Path(__file__).resolve().parent


def load(name, file):
    spec = importlib.util.spec_from_file_location(name, HERE / file)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


runner = load('runtime_runner', 'run.py')
cases = load('runtime_cases', 'make_cases.py')
OPTIONS = {'parser': ('src/parser/options.rs', 'ParserOptions'),
           'renderer': ('src/renderer/html/options.rs', 'HtmlRendererOptions')}
# Options without a probe of their own, and why.
UNPROBED = {
    'parser.mdx_compatible': 'needs the jsx Cargo feature and JSX output',
    'parser.max_nesting_depth': 'a safety limit that stays on in every profile',
    'renderer.base_url': 'only read by convert_md_links',
    'renderer.source_path': 'only read by convert_md_links',
    'renderer.code_annotation_meta_key': 'only read by code_annotations',
    'renderer.code_annotation_syntax': 'only read by code_annotations',
    'renderer.autolink_patterns': 'only read by autolink_urls',
}


def public_options(side):
    """The option fields of the core, with their types."""
    path, struct = OPTIONS[side]
    source = (HERE.parents[1] / path).read_text()
    body = source.split(f'pub struct {struct} {{', 1)[1].split('\n}\n', 1)[0]
    return dict(re.findall(r'^ *pub (\w+): (.+?),(?: *//.*)?$', body, re.M))


def preset(name):
    """The flags a parser preset sets, with everything it inherits."""
    source = (HERE.parents[1] / OPTIONS['parser'][0]).read_text()
    body = source.split(f'pub fn {name}()', 1)[1].split('\n    }\n', 1)[0]
    parent = re.search(r'\.\.Self::(\w+)\(\)', body)
    own = {field: value == 'true' for field, value in re.findall(r'\b(\w+): (true|false)\b', body)}
    return (preset(parent[1]) if parent else {}) | own


class OptionCoverage(unittest.TestCase):
    """A changed core option has to reach the worker and the probes."""

    def test_worker_sets_every_public_option(self):
        worker = (HERE / 'worker.rs').read_text()
        for side, function in (('parser', 'fn options'), ('renderer', 'fn html_options')):
            body = worker.split(function, 1)[1].split('\n    }\n', 1)[0]
            flags = re.findall(r'^                (\w+),$', body, re.M)
            arms = re.split(r'^                "(\w+)" =>', body, flags=re.M)[1:]
            named = arms[::2]
            for name, arm in zip(named, arms[1::2]):
                self.assertEqual(re.findall(r'options\.(\w+) =', arm), [name])
            options = public_options(side)
            self.assertEqual(sorted(flags), sorted(name for name, kind in options.items() if kind == 'bool'))
            self.assertEqual(sorted(named), sorted(name for name, kind in options.items() if kind != 'bool'))

    def test_every_public_option_has_a_probe_or_a_reason(self):
        options = {f'{side}.{name}' for side in OPTIONS for name in public_options(side)}
        probed = {feature['feature'] for feature in cases.FEATURES}
        self.assertEqual(probed | UNPROBED.keys(), options)
        self.assertFalse(probed & UNPROBED.keys())

    def test_probes_change_only_the_option_they_name(self):
        for feature in cases.FEATURES:
            flat = [{f'{side}.{name}': value for side in OPTIONS for name, value in feature[key][side].items()}
                    for key in ('off', 'on')]
            changed = {name for name in flat[0] | flat[1] if flat[0].get(name) != flat[1].get(name)}
            self.assertEqual(changed, {feature['feature']})

    def test_ffm_profile_matches_the_preset(self):
        enabled = {name: True for name, value in preset('ffm').items() if value}
        enabled.pop('allow_link_refs')  # On in every preset, so no profile names it.
        self.assertEqual(cases.FFM, enabled)


class MeasurementContracts(unittest.TestCase):
    def test_active_toggle_must_change_output(self):
        value = {'html': '<p>text</p>', 'ast_debug': 'Document'}
        with self.assertRaises(AssertionError):
            runner.check_effect({'name': 'inactive', 'expected_effect': 'html'},
                                {'off': value, 'on': value})

    def test_ast_only_toggle_must_leave_html_alone(self):
        off = {'html': 'same', 'ast_debug': 'flat'}
        case = {'name': 'alt', 'expected_effect': 'ast'}
        runner.check_effect(case, {'off': off, 'on': {'html': 'same', 'ast_debug': 'nested'}})
        for changed in (off, {'html': 'other', 'ast_debug': 'nested'}):
            with self.assertRaises(AssertionError):
                runner.check_effect(case, {'off': off, 'on': changed})

    def test_same_html_is_insufficient_for_same_output_ablation(self):
        with self.assertRaises(AssertionError):
            runner.check_effect({'name': 'metadata-lost', 'expected_effect': 'none'},
                                {'off': {'html': '', 'ast_debug': 'metadata'},
                                 'on': {'html': '', 'ast_debug': 'empty'}})

    def test_ratios_are_paired_not_ratio_of_medians(self):
        case = {'name': 'x'}
        rows = [{'case': 'x', 'mode': 'reuse', 'round': 0,
                 'off': {'elapsed_ns': off, 'iterations': 1},
                 'on': {'elapsed_ns': on, 'iterations': 1}}
                for off, on in [(1, 100), (10, 20), (100, 50)]]
        verification = {'x': {'html_equal': True, 'ast_equal': True,
                              'values': {'off': {'html': 'x'}, 'on': {'html': 'x'}}}}
        result = runner.summarize([case], rows, verification)[0]
        self.assertEqual(result['on_over_off'], 2)
        self.assertEqual(result['ratio_min'], 0.5)
        self.assertEqual(result['ratio_max'], 100)

    def test_post_timing_checks_include_ast_and_node_count(self):
        expected = {'html': '<p>x</p>', 'ast_debug': 'x', 'children': 1}
        for key, value in [('html', 'other'), ('ast_debug', 'other'), ('children', 2)]:
            self.assertFalse(runner.matches(expected | {key: value}, expected))


if __name__ == '__main__':
    unittest.main()
