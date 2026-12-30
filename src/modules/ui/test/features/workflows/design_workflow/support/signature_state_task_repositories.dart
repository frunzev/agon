import 'dart:math';

import 'package:agent_orchestration/shared/data/models/run.dart';
import 'package:agent_orchestration/shared/data/models/task.dart';

import '../../../../shared/data/fakes/support/task_inputs.dart';
import '../../../../support/fakes.dart';
import '../../../../support/random_signature_workflows.dart';

typedef SignatureStateRepositories = ({
  List<WorkflowInSignatureState> choices,
  FakeWorkflowRepository flows,
  FakeTaskRepository tasks,
});

SignatureStateRepositories buildRandomSignatureStateRepositories(
  Random random,
) {
  final List<WorkflowInSignatureState> choices =
      randomWorkflowsInSignatureStates(random);
  final FakeWorkflowRepository flows = buildSignatureStateRepository(choices);
  final FakeTaskRepository tasks = buildTaskRepository(
    tasks: const <Task>[],
    runs: const <Run>[],
    workflows: flows,
  );
  return (choices: choices, flows: flows, tasks: tasks);
}
