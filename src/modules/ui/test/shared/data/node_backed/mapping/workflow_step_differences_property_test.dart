import 'dart:math';

import 'package:agent_orchestration/shared/bridge/codecs/workflow_views.dart'
    as node;
import 'package:agent_orchestration/shared/data/models/diff_line.dart';
import 'package:agent_orchestration/shared/data/models/workflow.dart';
import 'package:agent_orchestration/shared/data/node_backed/mapping.dart';
import 'package:agent_orchestration/shared/data/rules/document_line_diff.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../../support/random_inputs.dart';

const List<String> _stepNames = <String>['plan', 'build', 'test', 'ship'];
const Map<String, String> _labels = <String, String>{
  'model': 'Model',
  'effort': 'Effort',
  'task': 'Task',
};
const List<String> _sites = <String>['a.co', 'b.co'];
const int _pairCount = 400;

typedef _Step = ({Map<String, String> settings, Set<String> sites});
typedef _Workflow = Map<String, _Step>;

_Step _randomStep(Random random) {
  return (
    settings: <String, String>{
      for (final String setting in _labels.keys)
        if (setting != 'effort' || random.nextBool())
          setting: pickOne(random, <String>['one', 'two', 'three']),
    },
    sites: <String>{
      for (final String site in _sites)
        if (random.nextInt(3) == 0) site,
    },
  );
}

_Workflow _randomWorkflow(Random random) {
  final List<String> names = List<String>.of(_stepNames)..shuffle(random);
  return <String, _Step>{
    for (final String name in names)
      if (random.nextInt(3) > 0) name: _randomStep(random),
  };
}

_Workflow _editWorkflow(Random random, _Workflow before) {
  return <String, _Step>{
    for (final MapEntry<String, _Step> step in before.entries)
      if (random.nextInt(4) > 0)
        step.key: random.nextInt(3) == 0 ? _randomStep(random) : step.value,
  };
}

String _quote(String site) => '"$site"';

String _writeWorkflow(_Workflow workflow) {
  return <String>[
    'name: release',
    'steps:',
    for (final MapEntry<String, _Step> step in workflow.entries) ...<String>[
      '  - name: ${step.key}',
      '    agent: claude-code',
      for (final MapEntry<String, String> setting
          in step.value.settings.entries)
        '    ${setting.key}: ${setting.value}',
      '    asks_for_approval: same as the project',
      if (step.value.sites.isNotEmpty)
        '    egress: [${step.value.sites.map(_quote).join(', ')}]',
    ],
  ].join('\n');
}

Map<String, String> _describeChanges(_Workflow before, _Workflow after) {
  return <String, String>{
    for (final WorkflowDifference difference in listDocumentDifferences(
      <node.DiffLine>[
        for (final DiffLine line in compareDocumentLines(
          _writeWorkflow(before),
          _writeWorkflow(after),
        ))
          node.DiffLine(
            change: node.DiffLineChange.decode(line.change.wireName),
            text: line.text,
          ),
      ],
    ))
      difference.subject: difference.change,
  };
}

String? _expectSettingChange(String? before, String? after) {
  if (before == after) {
    return null;
  }
  if (after == null) {
    return 'No longer $before';
  }
  return before == null ? 'Now $after' : '$before, now $after';
}

void main() {
  test(
    'test_list_document_differences_property_every_line_names_its_step',
    () {
      final Random random = seededRandom(74203);
      for (int i = 0; i < _pairCount; i += 1) {
        final _Workflow before = _randomWorkflow(random);
        final _Workflow after = random.nextBool()
            ? _randomWorkflow(random)
            : _editWorkflow(random, before);

        final Map<String, String> shown = _describeChanges(before, after);

        for (final String step in _stepNames) {
          final bool isNew =
              !before.containsKey(step) && after.containsKey(step);
          final bool isGone =
              before.containsKey(step) && !after.containsKey(step);
          expect(shown['Step $step'] == 'Added', isNew);
          expect(shown['Step $step'] == 'Removed', isGone);
          for (final MapEntry<String, String> label in _labels.entries) {
            expect(
              shown['${label.value} for $step'],
              _expectSettingChange(
                before[step]?.settings[label.key],
                after[step]?.settings[label.key],
              ),
            );
          }

          final Set<String> newSites = (after[step]?.sites ?? <String>{})
              .difference(before[step]?.sites ?? <String>{});
          final String siteChange = shown['Network for $step'] ?? '';
          for (final String site in _sites) {
            expect(
              readNewSites(siteChange).contains(site),
              newSites.contains(site),
            );
          }
        }
      }
    },
  );

  test('test_list_document_differences_property_a_new_order_is_told', () {
    final Random random = seededRandom(74204);
    for (int i = 0; i < _pairCount; i += 1) {
      final _Workflow before = _randomWorkflow(random);
      final List<String> names = before.keys.toList()..shuffle(random);
      final _Workflow after = <String, _Step>{
        for (final String name in names) name: before[name]!,
      };

      final Map<String, String> shown = _describeChanges(before, after);

      expect(shown.isEmpty, _writeWorkflow(before) == _writeWorkflow(after));
      expect(shown.values.toSet().difference(<String>{'Moved'}), isEmpty);
    }
  });
}
