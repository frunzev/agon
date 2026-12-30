import 'dart:math';

import 'package:agent_orchestration/shared/bridge/codecs/change_values.dart'
    as node;
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/workflow.dart';
import 'package:agent_orchestration/shared/data/node_backed.dart';
import 'package:agent_orchestration/shared/data/repository/record_not_found.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';
import '../../../support/workflow_lookup.dart';
import 'support/simulated_workflow_node.dart';
import 'support/workflow_repository_harness.dart';

const int _draftIterations = 10;
const List<String> _states = <String>[
  signedState,
  changedState,
  unsignedState,
];

List<String> _listNodeWorkflowIds(SimulatedWorkflowNode simulated) {
  return <String>[
    for (final Map<String, Object?> view in simulated.views)
      (view['workflow']! as Map<String, Object?>)['id']! as String,
  ];
}

void _expectMirrorsNode(
  NodeBackedWorkflowRepository repository,
  SimulatedWorkflowNode simulated,
) {
  expect(<String>[
    for (final Workflow workflow in repository.listWorkflows())
      workflow.id.value,
  ], _listNodeWorkflowIds(simulated));
  for (final Map<String, Object?> view in simulated.views) {
    final String workflowId =
        (view['workflow']! as Map<String, Object?>)['id']! as String;
    final WorkflowChange? change = repository.findPendingChange(
      WorkflowId(workflowId),
    );
    expect(change != null, view['signature_state'] == changedState);
  }
}

void main() {
  test('test_load_property_mirrors_node_workflows_and_changes', () async {
    final Random random = seededRandom(9901);
    for (int i = 0; i < _draftIterations; i += 1) {
      final SimulatedWorkflowNode simulated = SimulatedWorkflowNode(
        pollsBeforeDraftIsDone: 0,
      );
      final int count = random.nextInt(5);
      for (int j = 0; j < count; j += 1) {
        simulated.addWorkflow(
          name: 'flow-$j',
          state: pickOne(random, _states),
        );
      }
      final NodeBackedWorkflowRepository repository =
          buildSimulatedWorkflowRepository(simulated);
      await repository.load();
      _expectMirrorsNode(repository, simulated);
      repository.dispose();
    }
  });

  test('test_sign_workflow_property_change_waits_until_signed', () async {
    final Random random = seededRandom(9902);
    final SimulatedWorkflowNode simulated = SimulatedWorkflowNode(
      pollsBeforeDraftIsDone: 0,
    );
    for (int j = 0; j < 3; j += 1) {
      simulated.addWorkflow(name: 'flow-$j', state: pickOne(random, _states));
    }
    final NodeBackedWorkflowRepository repository =
        buildSimulatedWorkflowRepository(simulated);
    await repository.load();

    for (int i = 0; i < propertyIterations; i += 1) {
      final Workflow workflow = pickOne(random, repository.listWorkflows());
      switch (random.nextInt(4)) {
        case 0:
          final Workflow saved = await repository.saveWorkflow(workflow);
          expect(saved.id, workflow.id);
        case 1:
          final Workflow signed = await repository.signWorkflow(workflow);
          expect(signed.signature?.signedBy.value, simulatedSignerId);
          expect(repository.findPendingChange(workflow.id), isNull);
        case 2:
          if (repository.findPendingChange(workflow.id) == null) {
            await expectLater(
              repository.discardChange(workflow.id),
              throwsA(isA<RecordNotFound>()),
            );
          } else {
            await repository.discardChange(workflow.id);
            expect(repository.findPendingChange(workflow.id), isNull);
          }
        case 3:
          simulated.addWorkflow(name: 'remote-$i', state: changedState);
          await repository.applyChange(
            const node.AreaChanged(area: node.ChangeArea.workflows),
          );
      }
      _expectMirrorsNode(repository, simulated);
    }
    await expectLater(
      repository.signWorkflow(
        buildUnlistedWorkflow(const WorkflowId('missing')),
      ),
      throwsA(isA<RecordNotFound>()),
    );
    repository.dispose();
  });
}
