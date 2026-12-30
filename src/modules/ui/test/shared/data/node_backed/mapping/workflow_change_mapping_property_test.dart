import 'dart:math';

import 'package:agent_orchestration/shared/bridge/codecs/workflow_views.dart'
    as node;
import 'package:agent_orchestration/shared/data/models/workflow.dart';
import 'package:agent_orchestration/shared/data/node_backed/mapping.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../../support/random_inputs.dart';
import 'support/document_difference_descriptions.dart';
import 'support/workflow_view_values.dart';

typedef _PaddedDocument = ({
  List<node.DiffLine> lines,
  List<node.DiffLine> padded,
});

List<node.DiffLine> _insertUnchangedLines(
  Random random,
  List<node.DiffLine> lines,
) {
  return insertDiffLines(random, lines, change: node.DiffLineChange.unchanged);
}

_PaddedDocument _randomPaddedDocument(Random random) {
  final List<node.DiffLine> lines = randomNodeDiffLines(random, leastCount: 0);
  return (lines: lines, padded: _insertUnchangedLines(random, lines));
}

Map<String, Object?> _changedViewJson(Random random) {
  return buildNodeRuleViewJson(random, node.SignatureState.changedNotSigned);
}

void main() {
  test('test_list_document_differences_property_keeps_order_and_text', () {
    final Random random = seededRandom(74101);
    for (int i = 0; i < propertyIterations; i += 1) {
      final List<node.DiffLine> lines = randomNodeDiffLines(
        random,
        leastCount: 0,
      );

      expect(
        describeDifferences(listDocumentDifferences(lines)),
        expectShownLines(lines),
      );
    }
  });

  test('test_list_document_differences_property_unchanged_lines_add_none', () {
    final Random random = seededRandom(74102);
    for (int i = 0; i < propertyIterations; i += 1) {
      final _PaddedDocument document = _randomPaddedDocument(random);

      expect(
        describeDifferences(listDocumentDifferences(document.padded)),
        describeDifferences(listDocumentDifferences(document.lines)),
      );
    }
  });

  test('test_list_document_differences_property_result_is_frozen', () {
    final Random random = seededRandom(74103);
    for (int i = 0; i < propertyIterations; i += 1) {
      final List<WorkflowDifference> differences = listDocumentDifferences(
        randomNodeDiffLines(random, leastCount: 0),
      );
      const WorkflowDifference extra = WorkflowDifference(
        subject: addedSubject,
        change: '',
      );

      expect(() => differences.add(extra), throwsUnsupportedError);
    }
  });

  test('test_summarize_document_changes_property_counts_every_change', () {
    final Random random = seededRandom(74104);
    for (int i = 0; i < propertyIterations; i += 1) {
      final List<node.DiffLine> lines = randomNodeDiffLines(
        random,
        leastCount: 0,
      );
      final List<WorkflowDifference> differences = listDocumentDifferences(
        lines,
      );
      final int otherCount = differences.length - 1;

      final String summary = summarizeDocumentChanges(lines);

      if (differences.isEmpty) {
        expect(summary, 'Needs a new signature');
        continue;
      }
      expect(summary, startsWith(differences.first.subject));
      expect(summary.contains('$otherCount more changes'), otherCount > 0);
    }
  });

  test('test_summarize_document_changes_property_new_sites_come_first', () {
    final Random random = seededRandom(74105);
    for (int i = 0; i < propertyIterations; i += 1) {
      final String site = 'site-${random.nextInt(1000)}.co';
      final List<node.DiffLine> lines = <node.DiffLine>[
        ...randomNodeDiffLines(random, leastCount: 0),
        node.DiffLine(
          change: node.DiffLineChange.added,
          text: '    egress: ["$site"]',
        ),
      ];

      expect(
        summarizeDocumentChanges(lines),
        'Adds $site to its network allowlist',
      );
    }
  });

  test('test_summarize_document_changes_property_unchanged_count_nothing', () {
    final Random random = seededRandom(74106);
    for (int i = 0; i < propertyIterations; i += 1) {
      final _PaddedDocument document = _randomPaddedDocument(random);

      expect(
        summarizeDocumentChanges(document.padded),
        summarizeDocumentChanges(document.lines),
      );
    }
  });

  test(
    'test_map_pending_change_from_node_property_only_for_changed_state',
    () {
      final Random random = seededRandom(74107);
      for (int i = 0; i < propertyIterations; i += 1) {
        final node.WorkflowView view = randomNodeRuleView(random);
        final bool isChanged =
            view.signatureState == node.SignatureState.changedNotSigned;

        expect(mapPendingChangeFromNode(view) != null, isChanged);
      }
    },
  );

  test('test_map_pending_change_from_node_property_holds_both_diff_sides', () {
    final Random random = seededRandom(74108);
    for (int i = 0; i < propertyIterations; i += 1) {
      final node.WorkflowView view = node.WorkflowView.fromJson(
        _changedViewJson(random),
      );
      final WorkflowChange change = mapPendingChangeFromNode(view)!;
      final String changedSide = keepDocumentSide(
        view.changes,
        droppedChange: node.DiffLineChange.removed,
      );

      expect(change.workflowId, view.workflow.id);
      expect(change.changedBy, view.changedBy);
      expect(change.changedAt, view.changedAt);
      expect(change.signedVersionRuns, view.signedVersionRuns);
      expect(change.signedDocument, expectSignedDocument(view));
      expect(change.changedDocument, changedSide);
      expect(change.summary, summarizeDocumentChanges(view.changes));
      expect(
        describeDifferences(change.differences),
        describeDifferences(listDocumentDifferences(view.changes)),
      );
    }
  });

  test(
    'test_map_pending_change_from_node_property_rejects_unsigned_change',
    () {
      final Random random = seededRandom(74109);
      for (int i = 0; i < propertyIterations; i += 1) {
        final Map<String, Object?> json = _changedViewJson(random);
        final Map<String, Object?> workflow =
            json['workflow']! as Map<String, Object?>;
        json['workflow'] = <String, Object?>{...workflow, 'signature': null};
        final node.WorkflowView view = node.WorkflowView.fromJson(json);

        expect(() => mapPendingChangeFromNode(view), throwsFormatException);
      }
    },
  );

  test('test_map_pending_change_from_node_property_unknown_who_and_when', () {
    final Random random = seededRandom(74110);
    for (int i = 0; i < propertyIterations; i += 1) {
      final Map<String, Object?> json = _changedViewJson(random);
      final String missingField = pickOne(random, <String>[
        'changed_at',
        'changed_by',
      ]);
      json[missingField] = null;
      final node.WorkflowView view = node.WorkflowView.fromJson(json);

      final WorkflowChange? change = mapPendingChangeFromNode(view);

      expect(change?.changedAt, view.changedAt);
      expect(change?.changedBy, view.changedBy);
      expect(change?.workflowId, view.workflow.id);
    }
  });
}
