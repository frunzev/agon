import 'dart:math';

import 'package:agent_orchestration/data/models/workflow.dart';

import '../../../support/random_inputs.dart';
import 'workflow_inputs.dart';

typedef SeededWorkflowPick = ({SeededWorkflows seeded, Workflow workflow});

List<SeededWorkflowPick> pickSeededWorkflows(Random random) {
  final List<SeededWorkflowPick> picks = <SeededWorkflowPick>[];
  for (int i = 0; i < propertyIterations; i += 1) {
    final SeededWorkflows? seeded = seedRandomWorkflows(random);
    if (seeded == null) {
      continue;
    }
    final Workflow workflow = pickOne(random, seeded.workflows);
    picks.add((seeded: seeded, workflow: workflow));
  }
  return picks;
}

Workflow randomSignedWorkflow(Random random, {required int index}) {
  return randomValidWorkflow(
    random,
    index: index,
    signature: buildSampleSignature(),
  );
}
