import 'dart:math';

import 'package:agent_orchestration/data/models/workflow.dart';

import '../../../support/random_inputs.dart';
import 'workflow_usage_inputs.dart';

typedef WorkflowSelection = List<Workflow> Function(WorkflowUsage usage);

typedef PickedWorkflowCheck = Future<void> Function(
  Random random,
  WorkflowUsage usage,
  Workflow picked,
);

Future<void> checkEachPickedLinkedWorkflow({
  required int seed,
  required WorkflowSelection select,
  required PickedWorkflowCheck check,
}) async {
  final Random random = seededRandom(seed);

  for (int i = 0; i < propertyIterations; i += 1) {
    final WorkflowUsage usage = seedLinkedWorkflowUsage(random);
    final List<Workflow> candidates = select(usage);
    if (candidates.isEmpty) {
      continue;
    }
    final Workflow picked = pickOne(random, candidates);
    await check(random, usage, picked);
  }
}
