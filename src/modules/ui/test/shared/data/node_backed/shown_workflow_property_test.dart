import 'dart:convert';
import 'dart:math';

import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/workflow.dart';
import 'package:agent_orchestration/shared/data/node_backed.dart';
import 'package:agent_orchestration/shared/data/repository/people_facing_refusal.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';
import 'support/node_backed_harness.dart' show buildSingleWorkspaceRepository;
import 'support/simulated_node_replies.dart';
import 'support/simulated_workflow_node.dart';
import 'support/simulated_workflow_views.dart';

const String _prefix = 'test_node_backed_workflow_repository_sign_workflow';
const int _iterations = 20;
const int _mostWorkflows = 4;
const List<String> _unsignedStates = <String>[unsignedState, changedState];

final class _SigningRig {
  _SigningRig(this.random) {
    final int count = 1 + random.nextInt(_mostWorkflows);
    for (int i = 0; i < count; i += 1) {
      node.addWorkflow(
        name: 'flow-$i',
        state: pickOne(random, _unsignedStates),
      );
    }
  }

  final Random random;
  final SimulatedWorkflowNode node = SimulatedWorkflowNode(
    pollsBeforeDraftIsDone: 0,
  );
  final List<Object?> sentFingerprints = <Object?>[];
  late final NodeBackedWorkflowRepository repository =
      NodeBackedWorkflowRepository(
        channel: buildSimulatedChannel(_answer),
        workspaceRepository: buildSingleWorkspaceRepository(),
      );

  String _answer(String inputJson) {
    final SimulatedCommand command = jsonDecode(inputJson) as SimulatedCommand;
    if (command['command'] == 'sign_workflow') {
      sentFingerprints.add(command['fingerprint']);
    }
    return node.answer(inputJson);
  }

  Map<String, Object?> findView(WorkflowId workflowId) {
    return node.views.firstWhere(
      (Map<String, Object?> view) =>
          (view['workflow']! as Map<String, Object?>)['id'] ==
          workflowId.value,
    );
  }

  void changeElsewhere(WorkflowId workflowId) {
    final Map<String, Object?> view = findView(workflowId);
    final Map<String, Object?> changed = <String, Object?>{
      ...view['workflow']! as Map<String, Object?>,
      'agents': <Object?>[
        buildSimulatedAgentJson('planted-${random.nextInt(1000)}', 'planted'),
      ],
    };
    node.views[node.views.indexOf(view)] = buildSimulatedWorkflowView(
      changed,
      view['signature_state']! as String,
    );
  }
}

Future<Object?> _findProblem(Future<void> Function() sign) async {
  try {
    await sign();
  } on Object catch (problem) {
    return problem;
  }
  return null;
}

void main() {
  test('${_prefix}_property_a_workflow_changed_after_it_was_shown_is_not_'
      'signed_and_shows_anew', () async {
    final Random random = seededRandom(75831);
    for (int i = 0; i < _iterations; i += 1) {
      final _SigningRig rig = _SigningRig(random);
      final NodeBackedWorkflowRepository repository = rig.repository;
      await repository.load();
      final Workflow shown = pickOne(random, repository.listWorkflows());
      final Object? state = rig.findView(shown.id)['signature_state'];
      rig.changeElsewhere(shown.id);
      if (random.nextBool()) {
        await repository.load();
      }

      final Object? problem = await _findProblem(
        () => repository.signWorkflow(shown),
      );

      final Map<String, Object?> stored = rig.findView(shown.id);
      final Workflow shownNow = repository.findWorkflow(shown.id);
      expect(problem, isA<PeopleFacingRefusal>());
      expect(
        (problem! as PeopleFacingRefusal).message,
        changedWorkflowProblem,
      );
      expect(rig.sentFingerprints, <Object?>[shown.fingerprint]);
      expect(stored['signature_state'], state);
      expect(shownNow.fingerprint, stored['fingerprint']);
      expect(shownNow.fingerprint, isNot(shown.fingerprint));
      repository.dispose();
    }
  });

  test('${_prefix}_property_the_workflow_as_it_is_shown_is_signed', () async {
    final Random random = seededRandom(75832);
    for (int i = 0; i < _iterations; i += 1) {
      final _SigningRig rig = _SigningRig(random);
      final NodeBackedWorkflowRepository repository = rig.repository;
      await repository.load();
      final Workflow shown = pickOne(random, repository.listWorkflows());

      final Workflow signed = await repository.signWorkflow(shown);

      expect(rig.sentFingerprints, <Object?>[shown.fingerprint]);
      expect(signed.signature, isNotNull);
      expect(repository.findPendingChange(shown.id), isNull);
      repository.dispose();
    }
  });
}
