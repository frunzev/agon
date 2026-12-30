import 'dart:math';

import 'package:agent_orchestration/shared/data/models/workflow.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../../support/random_inputs.dart';
import 'workflow_contract_checks.dart';
import 'workflow_contract_rigs.dart';
import 'workflow_contract_steps.dart';

typedef WorkflowEditTarget = ({String key, Workflow before, bool wasPending});

String? pickListedWorkflowKey(Random random, WorkflowContractWorld world) {
  final List<String> keys = listWorkflowKeys(world);
  if (keys.isEmpty) {
    return null;
  }
  return pickOne(random, keys);
}

String? pickUndraftedKey(Random random, WorkflowContractWorld world) {
  final List<String> keys = listWorkflowKeys(world);
  if (keys.isEmpty) {
    return null;
  }
  return pickOne(random, keys);
}

WorkflowEditTarget? pickEditTarget(
  Random random,
  WorkflowContractWorld world,
) {
  final String? key = pickUndraftedKey(random, world);
  if (key == null) {
    return null;
  }
  return (
    key: key,
    before: findFirstListedWorkflow(world, key)!,
    wasPending: hasFirstPendingChange(world, key),
  );
}

void expectAcceptedEverywhere(
  WorkflowContractWorld world,
  List<WorkflowOutcome> outcomes,
) {
  expectWorkflowOutcomesAgree(outcomes);
  expectWorkflowStateAgrees(world);
  expect(isWorkflowStepRefused(outcomes), isFalse);
}

void expectPendingChangeAfterEdit(
  WorkflowContractWorld world,
  WorkflowEditTarget target,
) {
  final bool isSigned = target.before.signature != null;
  expect(
    hasFirstPendingChange(world, target.key),
    isSigned || target.wasPending,
  );
}
