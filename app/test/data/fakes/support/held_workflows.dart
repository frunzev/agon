import 'dart:math';

import 'package:agent_orchestration/data/fakes.dart';
import 'package:agent_orchestration/data/models/workflow.dart';

import 'workflow_inputs.dart';

typedef HeldWorkflow = ({
  Workflow workflow,
  FakeWorkflowRepository repository,
});

typedef HeldWorkflows = ({
  List<Workflow> workflows,
  FakeWorkflowRepository repository,
});

FakeWorkflowRepository buildUnchangedWorkflowRepository(
  List<Workflow> workflows,
) {
  return buildWorkflowRepository(
    workflows: workflows,
    changes: const <WorkflowChange>[],
  );
}

Workflow randomSignedWorkflow(Random random, int index) {
  return randomValidWorkflow(
    random,
    index: index,
    signature: buildSampleSignature(),
  );
}

HeldWorkflow holdRandomUnsignedWorkflow(Random random, int index) {
  final Workflow workflow = randomValidWorkflow(
    random,
    index: index,
    signature: null,
  );
  return (
    workflow: workflow,
    repository: buildUnchangedWorkflowRepository(<Workflow>[workflow]),
  );
}

HeldWorkflow holdRandomSignedWorkflow(Random random, int index) {
  final Workflow workflow = randomSignedWorkflow(random, index);
  return (
    workflow: workflow,
    repository: buildUnchangedWorkflowRepository(<Workflow>[workflow]),
  );
}

HeldWorkflows holdRandomSeededWorkflows(Random random) {
  final List<Workflow> workflows = randomSeededWorkflows(random);
  return (
    workflows: workflows,
    repository: buildUnchangedWorkflowRepository(workflows),
  );
}
