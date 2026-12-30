import 'dart:math';

import 'package:agent_orchestration/features/workflows/design_workflow/workflow_text.dart';
import 'package:agent_orchestration/shared/bridge/codecs/workflow_values.dart'
    as node;
import 'package:agent_orchestration/shared/bridge/codecs/workflow_views.dart'
    as node;
import 'package:agent_orchestration/shared/bridge/codecs/workspace_values.dart'
    show encodeWorkspaceScope;
import 'package:agent_orchestration/shared/data/models/workflow.dart';
import 'package:agent_orchestration/shared/data/node_backed/mapping.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../../support/random_inputs.dart';
import 'support/workflow_view_values.dart';

node.WorkflowView _randomViewIn(Random random, node.SignatureState state) {
  return node.WorkflowView.fromJson(buildNodeRuleViewJson(random, state));
}

void main() {
  test('test_read_signed_document_property_rebuilds_the_signed_side', () {
    final Random random = seededRandom(74201);
    for (int i = 0; i < propertyIterations; i += 1) {
      final node.WorkflowView view = _randomViewIn(
        random,
        node.SignatureState.changedNotSigned,
      );
      final String signedSide = keepDocumentSide(
        view.changes,
        droppedChange: node.DiffLineChange.added,
      );

      expect(readSignedDocument(view), signedSide);
    }
  });

  test(
    'test_read_signed_document_property_unchanged_view_is_its_document',
    () {
      final Random random = seededRandom(74202);
      for (int i = 0; i < propertyIterations; i += 1) {
        final node.SignatureState state = pickOne(
          random,
          <node.SignatureState>[
            node.SignatureState.signed,
            node.SignatureState.notSignedYet,
          ],
        );
        final node.WorkflowView view = _randomViewIn(random, state);

        expect(readSignedDocument(view), view.document);
      }
    },
  );

  test('test_read_signed_document_property_added_lines_change_nothing', () {
    final Random random = seededRandom(74203);
    for (int i = 0; i < propertyIterations; i += 1) {
      final node.WorkflowView view = _randomViewIn(
        random,
        node.SignatureState.changedNotSigned,
      );
      final node.WorkflowView padded = replaceViewChanges(
        view,
        insertDiffLines(
          random,
          view.changes,
          change: node.DiffLineChange.added,
        ),
      );

      expect(readSignedDocument(padded), readSignedDocument(view));
    }
  });

  test('test_map_workflow_from_node_property_keeps_every_graph_field', () {
    final Random random = seededRandom(74204);
    for (int i = 0; i < propertyIterations; i += 1) {
      final node.WorkflowView view = randomNodeRuleView(random);
      final node.Workflow wire = view.workflow;
      final Workflow workflow = mapWorkflowFromNode(view);

      expect(workflow.id, wire.id);
      expect(workflow.name, wire.name);
      expect(workflow.fingerprint, view.fingerprint);
      expect(
        encodeWorkspaceScope(workflow.availability),
        encodeWorkspaceScope(wire.availability),
      );
      expect(workflow.agents, wire.agents);
      expect(workflow.connections, wire.connections);
    }
  });

  test('test_map_workflow_from_node_property_shown_state_is_node_state', () {
    final Random random = seededRandom(74205);
    for (int i = 0; i < propertyIterations; i += 1) {
      final node.WorkflowView view = randomNodeRuleView(random);
      final SignatureState shownState = findSignatureState(
        mapWorkflowFromNode(view),
        mapPendingChangeFromNode(view),
      );

      expect(shownState, readModelSignatureState(view.signatureState));
    }
  });

  test('test_map_workflow_from_node_property_graph_lists_are_frozen', () {
    final Random random = seededRandom(74206);
    for (int i = 0; i < propertyIterations; i += 1) {
      final Workflow workflow = mapWorkflowFromNode(
        randomNodeRuleView(random),
      );

      expect(workflow.agents.clear, throwsUnsupportedError);
      expect(workflow.connections.clear, throwsUnsupportedError);
    }
  });
}
