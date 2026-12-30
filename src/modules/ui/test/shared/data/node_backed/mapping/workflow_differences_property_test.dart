import 'dart:math';

import 'package:agent_orchestration/shared/bridge/codecs/workflow_views.dart'
    as node;
import 'package:agent_orchestration/shared/data/models/workflow.dart';
import 'package:agent_orchestration/shared/data/node_backed/mapping.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../../support/random_inputs.dart';
import 'support/document_difference_descriptions.dart';

const Map<String, String> _labels = <String, String>{
  'model': 'Model',
  'effort': 'Effort',
  'task': 'Task',
};

node.DiffLine _line(node.DiffLineChange change, String text) {
  return node.DiffLine(change: change, text: text);
}

void main() {
  test('test_list_document_differences_property_names_the_changed_step', () {
    final Random random = seededRandom(74201);
    for (int i = 0; i < propertyIterations; i += 1) {
      final String step = 'step-${random.nextInt(100)}';
      final String setting = pickOne(random, _labels.keys.toList());
      final String before = 'old-${random.nextInt(100)}';
      final String after = 'new-${random.nextInt(100)}';
      final node.DiffLine removed = _line(
        node.DiffLineChange.removed,
        '    $setting: $before',
      );
      final node.DiffLine added = _line(
        node.DiffLineChange.added,
        '    $setting: $after',
      );
      final Map<String, List<node.DiffLine>> changes =
          <String, List<node.DiffLine>>{
            '$before, now $after': <node.DiffLine>[removed, added],
            'Now $after': <node.DiffLine>[added],
            'No longer $before': <node.DiffLine>[removed],
          };

      for (final MapEntry<String, List<node.DiffLine>> change
          in changes.entries) {
        final List<WorkflowDifference> differences = listDocumentDifferences(
          <node.DiffLine>[
            _line(node.DiffLineChange.unchanged, 'name: release'),
            _line(node.DiffLineChange.unchanged, '  - name: $step'),
            ...change.value,
          ],
        );

        expect(describeDifferences(differences), <List<String>>[
          <String>['${_labels[setting]} for $step', change.key],
        ]);
      }
    }
  });

  test('test_list_document_differences_property_names_new_and_gone_steps', () {
    final Random random = seededRandom(74202);
    for (int i = 0; i < propertyIterations; i += 1) {
      final String gone = 'gone-${random.nextInt(100)}';
      final String created = 'new-${random.nextInt(100)}';

      final List<WorkflowDifference> differences = listDocumentDifferences(
        <node.DiffLine>[
          _line(node.DiffLineChange.removed, 'name: $gone'),
          _line(node.DiffLineChange.added, 'name: $created'),
          _line(node.DiffLineChange.removed, '  - name: $gone'),
          _line(node.DiffLineChange.added, '  - name: $created'),
        ],
      );

      expect(describeDifferences(differences), <List<String>>[
        <String>['Name', '$gone, now $created'],
        <String>['Step $gone', 'Removed'],
        <String>['Step $created', 'Added'],
      ]);
    }
  });
}
