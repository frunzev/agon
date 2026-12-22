import 'dart:math';

import 'package:agent_orchestration/data/models/workflow.dart';

import 'workflow_inputs.dart';

Workflow randomMaybeSignedWorkflow(Random random, int index) {
  return randomValidWorkflow(
    random,
    index: index,
    signature: random.nextBool() ? buildSampleSignature() : null,
  );
}
