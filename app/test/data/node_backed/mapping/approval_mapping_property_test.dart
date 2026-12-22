import 'dart:math';

import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/bridge/codecs/approval_values.dart'
    as node;
import 'package:agent_orchestration/bridge/codecs/approval_views.dart' as node;
import 'package:agent_orchestration/data/models/approval.dart';
import 'package:agent_orchestration/data/node_backed/mapping.dart';

import '../../../support/random_inputs.dart';
import 'support/random_approval_wires.dart';

void main() {
  test('test_map_signed_decision_from_node_property_keeps_every_field', () {
    final Random random = seededRandom(71603);
    for (int i = 0; i < propertyIterations; i += 1) {
      expectRandomDecisionMapsEveryField(random);
    }
  });

  test('test_map_signed_decision_from_node_property_'
      'signature_cannot_be_changed', () {
    final Random random = seededRandom(71605);
    for (int i = 0; i < propertyIterations; i += 1) {
      final SignedDecision decision = mapSignedDecisionFromNode(
        decodeRandomSignedDecision(random),
      );

      expect(() => decision.signature.add(0), throwsUnsupportedError);
    }
  });

  test('test_map_approval_view_from_node_property_keeps_the_request', () {
    final Random random = seededRandom(71606);
    for (int i = 0; i < propertyIterations; i += 1) {
      final MappedApprovalView mapped = mapRandomApprovalView(random);

      expectRequestKeepsTheWireFields(mapped.request, mapped.view.approval);
    }
  });

  test('test_map_approval_view_from_node_property_'
      'pending_exactly_without_a_decision', () {
    final Random random = seededRandom(71607);
    for (int i = 0; i < propertyIterations; i += 1) {
      final node.ApprovalView view = decodeRandomApprovalView(random);
      final node.SignedDecision? wireDecision = view.approval.decision;

      final ApprovalRequest request = mapApprovalViewFromNode(view);

      expect(request.isPending, wireDecision == null);
      expect(request.decision?.decision.name, wireDecision?.decision.name);
    }
  });

  test('test_map_approval_view_from_node_property_'
      'preview_only_for_improve_skill_with_a_change', () {
    final Random random = seededRandom(71608);
    for (int i = 0; i < propertyIterations; i += 1) {
      final node.ApprovalView view = decodeRandomApprovalView(random);

      final ApprovalAction action = mapApprovalViewFromNode(view).action;

      final bool isImproveSkill = view.approval.action is node.ImproveSkill;
      expect(action is ImproveSkillAction, isImproveSkill);
      if (action is ImproveSkillAction) {
        expect(action.preview == null, view.skillChange == null);
        expect(action.preview?.skillName, view.skillChange?.skillName);
      }
    }
  });
}
