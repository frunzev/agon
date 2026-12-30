import 'dart:math';

import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/workflow.dart';

import '../../../../support/random_inputs.dart';
import '../../../../support/workflow_lookup.dart';
import 'workflow_contract_rigs.dart';

const String _missingPrefix = 'flow-missing-';
const String _createdKeyPrefix = 'created-';
const int _largestMissingNumber = 1 << 30;

enum WorkflowContractAction {
  createWorkflow,
  saveWorkflow,
  signWorkflow,
  discardChange,
  deleteWorkflow,
}

String missingWorkflowKey(Random random) {
  return '$_missingPrefix${random.nextInt(_largestMissingNumber)}';
}

List<String> listWorkflowKeys(WorkflowContractWorld world) {
  final ContractWorkflowImplementation first = world.implementations.first;
  return <String>[
    for (final Workflow workflow in first.repository.listWorkflows())
      first.findKey(workflow.id),
  ];
}

String pickWorkflowKey(Random random, WorkflowContractWorld world) {
  final List<String> keys = listWorkflowKeys(world);
  if (keys.isEmpty || random.nextInt(5) == 0) {
    return missingWorkflowKey(random);
  }
  return pickOne(random, keys);
}

String pickWorkflowKeyFor(
  Random random,
  WorkflowContractWorld world,
  WorkflowContractAction action,
) {
  if (action != WorkflowContractAction.createWorkflow) {
    return pickWorkflowKey(random, world);
  }
  final List<String> sources = listWorkflowKeys(world);
  if (sources.isEmpty) {
    return missingWorkflowKey(random);
  }
  return pickOne(random, sources);
}

Workflow? findListedWorkflow(
  ContractWorkflowImplementation implementation,
  String key,
) {
  for (final Workflow workflow in implementation.repository.listWorkflows()) {
    if (implementation.findKey(workflow.id) == key) {
      return workflow;
    }
  }
  return null;
}

Workflow renameWorkflow(Workflow workflow, String name) {
  return Workflow(
    id: workflow.id,
    name: name,
    availability: workflow.availability,
    agents: workflow.agents,
    connections: workflow.connections,
    signature: workflow.signature,
  );
}

Workflow _resolveEdited(
  ContractWorkflowImplementation implementation,
  String key,
  String name,
) {
  final Workflow? listed = findListedWorkflow(implementation, key);
  final Workflow template =
      listed ?? implementation.repository.listWorkflows().first;
  final Workflow renamed = renameWorkflow(template, name);
  if (listed != null) {
    return renamed;
  }
  return Workflow(
    id: WorkflowId(key),
    name: renamed.name,
    availability: renamed.availability,
    agents: renamed.agents,
    connections: renamed.connections,
    signature: renamed.signature,
  );
}

Future<Workflow> _create(
  ContractWorkflowImplementation implementation,
  String sourceKey,
  String name,
  String key,
) async {
  final Workflow? source = findListedWorkflow(implementation, sourceKey);
  if (source == null) {
    throw StateError('there is no listed workflow $sourceKey to copy');
  }
  final Workflow unsaved = renameWorkflow(source, name);
  final Workflow created = await implementation.repository.createWorkflow(
    Workflow(
      id: const WorkflowId('unsaved'),
      name: unsaved.name,
      availability: unsaved.availability,
      agents: unsaved.agents,
      connections: unsaved.connections,
      signature: null,
    ),
  );
  implementation.idsByKey[key] = created.id.value;
  return created;
}

String _nextKey(WorkflowContractWorld world) {
  final int count = world.implementations.first.idsByKey.length;
  return '$_createdKeyPrefix$count';
}

String randomWorkflowName(Random random) {
  if (random.nextInt(4) == 0) {
    return pickOne(random, <String>['', 'Has Space', 'UPPER', 'n' * 41]);
  }
  return 'flow-${random.nextInt(_largestMissingNumber)}';
}

Future<Object?> _perform(
  ContractWorkflowImplementation implementation, {
  required WorkflowContractAction action,
  required String key,
  required String name,
  required String newKey,
}) {
  final WorkflowId workflowId = implementation.resolveKey(key);
  return switch (action) {
    WorkflowContractAction.createWorkflow => _create(
      implementation,
      key,
      name,
      newKey,
    ),
    WorkflowContractAction.saveWorkflow =>
      implementation.repository.saveWorkflow(
        _resolveEdited(implementation, key, name),
      ),
    WorkflowContractAction.signWorkflow =>
      implementation.repository.signWorkflow(
        implementation.repository.findShownWorkflow(workflowId),
      ),
    WorkflowContractAction.discardChange =>
      implementation.repository.discardChange(workflowId),
    WorkflowContractAction.deleteWorkflow =>
      implementation.repository.deleteWorkflow(workflowId),
  };
}

Future<List<WorkflowOutcome>> performWorkflowAction(
  Random random,
  WorkflowContractWorld world, {
  required WorkflowContractAction action,
  required String key,
}) {
  final String name = randomWorkflowName(random);
  final String newKey = _nextKey(world);
  return runOnEveryWorkflowRepository(
    world,
    (ContractWorkflowImplementation implementation) => _perform(
      implementation,
      action: action,
      key: key,
      name: name,
      newKey: newKey,
    ),
  );
}

Future<void> performRandomWorkflowSteps(
  Random random,
  WorkflowContractWorld world, {
  required int stepCount,
  required List<WorkflowContractAction> actions,
}) async {
  for (int step = 0; step < stepCount; step += 1) {
    final WorkflowContractAction action = pickOne(random, actions);
    final List<WorkflowOutcome> outcomes = await performWorkflowAction(
      random,
      world,
      action: action,
      key: pickWorkflowKeyFor(random, world, action),
    );
    expectWorkflowOutcomesAgree(outcomes);
    expectWorkflowStateAgrees(world);
  }
}
