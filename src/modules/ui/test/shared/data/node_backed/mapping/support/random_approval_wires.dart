import 'dart:math';

import 'package:agent_orchestration/shared/bridge/codecs/approval_values.dart'
    as node;
import 'package:agent_orchestration/shared/bridge/codecs/approval_views.dart'
    as node;
import 'package:agent_orchestration/shared/data/models/approval.dart';
import 'package:agent_orchestration/shared/data/node_backed/mapping.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../../bridge/support/random_run_json.dart';

typedef MappedApprovalView = ({
  node.ApprovalView view,
  ApprovalRequest request,
});

node.SignedDecision decodeRandomSignedDecision(Random random) {
  return node.SignedDecision.fromJson(randomSignedDecisionJson(random));
}

node.ApprovalView decodeRandomApprovalView(Random random) {
  return node.ApprovalView.fromJson(randomApprovalViewJson(random));
}

void expectRequestKeepsTheWireFields(
  ApprovalRequest request,
  node.ApprovalRequest wire,
) {
  expect(request.id, wire.id);
  expect(request.runId, wire.runId);
  expect(request.requestedBy, wire.requestedBy);
  expect(request.requestedAt, wire.requestedAt);
  expect(request.isWithdrawn, wire.isWithdrawn);
}

MappedApprovalView mapRandomApprovalView(Random random) {
  final node.ApprovalView view = decodeRandomApprovalView(random);
  final ApprovalRequest request = mapApprovalViewFromNode(view);
  return (view: view, request: request);
}

void expectRandomDecisionMapsEveryField(Random random) {
  final node.SignedDecision wire = decodeRandomSignedDecision(random);

  final SignedDecision decision = mapSignedDecisionFromNode(wire);

  expect(decision.decision.name, wire.decision.name);
  expect(decision.signature, orderedEquals(wire.signature));
}
