import 'dart:math';

import 'package:agent_orchestration/shared/data/models/approval.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/repository/people_facing_refusal.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';
import '../../bridge/support/random_run_json.dart';
import 'support/node_backed_approval_rig.dart';
import 'support/simulated_approval_node.dart';

const String _prefix = 'test_node_backed_approval_repository_decide_approval';
const int _changedIterations = 20;

typedef _ShownApproval = ({ApprovalRig rig, ApprovalRequest shown});

Future<_ShownApproval> _showWaitingApproval(Random random) async {
  final ApprovalRig rig = ApprovalRig()..addApprovals(random);
  final ApprovalId approvalId = ApprovalId(
    rig.node.addApprovalFromElsewhere(random),
  );
  rig.node.approvals[approvalId.value]!['decision'] = null;
  await rig.repository.load();
  return (rig: rig, shown: rig.repository.findApproval(approvalId));
}

void _changeSomething(Random random, ApprovalRig rig, ApprovalId approvalId) {
  final Map<String, Object?> stored = rig.node.approvals[approvalId.value]!;
  final String before = fingerprintApproval(stored);
  while (fingerprintApproval(stored) == before) {
    final String field = pickOne(random, <String>[
      'run_id',
      'action',
      'requested_by',
      'requested_at',
    ]);
    stored[field] = randomApprovalRequestJson(random)[field];
  }
}

Future<Object?> _findProblem(Future<void> Function() decide) async {
  try {
    await decide();
  } on Object catch (problem) {
    return problem;
  }
  return null;
}

void main() {
  test('${_prefix}_property_a_request_changed_after_it_was_shown_is_not_'
      'decided_and_shows_anew', () async {
    final Random random = seededRandom(75821);
    for (int i = 0; i < _changedIterations; i += 1) {
      final _ShownApproval scene = await _showWaitingApproval(random);
      final ApprovalRig rig = scene.rig;
      final ApprovalRequest shown = scene.shown;
      _changeSomething(random, rig, shown.id);
      if (random.nextBool()) {
        await rig.repository.load();
      }

      final Object? problem = await _findProblem(
        () => rig.repository.decideApproval(
          shown,
          pickOne(random, ApprovalDecision.values),
        ),
      );

      final Map<String, Object?> stored = rig.node.approvals[shown.id.value]!;
      final ApprovalRequest shownNow = rig.repository.findApproval(shown.id);
      expect(problem, isA<PeopleFacingRefusal>());
      expect(
        (problem! as PeopleFacingRefusal).message,
        changedApprovalProblem,
      );
      expect(stored['decision'], isNull);
      expect(shownNow.isPending, isTrue);
      expect(shownNow.fingerprint, fingerprintApproval(stored));
      expect(shownNow.fingerprint, isNot(shown.fingerprint));
    }
  });

  test('${_prefix}_property_the_request_as_it_is_shown_is_decided', () async {
    final Random random = seededRandom(75822);
    for (int i = 0; i < _changedIterations; i += 1) {
      final _ShownApproval scene = await _showWaitingApproval(random);
      final ApprovalRig rig = scene.rig;
      _changeSomething(random, rig, scene.shown.id);
      await rig.repository.load();
      final ApprovalDecision decision = pickOne(
        random,
        ApprovalDecision.values,
      );

      final ApprovalRequest decided = await rig.repository.decideApproval(
        rig.repository.findApproval(scene.shown.id),
        decision,
      );

      expect(decided.decision?.decision, decision);
    }
  });
}
