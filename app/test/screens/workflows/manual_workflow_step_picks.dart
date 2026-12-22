import 'dart:math';

import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/data/models/workflow.dart';

import '../../support/random_inputs.dart';
import 'manual_workflow_scene.dart';

typedef SelectedManualStep = ({Workflow workflow, WorkflowAgent chosen});

Future<SelectedManualStep> selectRandomManualStep(
  WidgetTester tester,
  Random random,
) async {
  final Workflow workflow = await openManualSceneWithSteps(tester, random);
  final WorkflowAgent chosen = pickOne(random, workflow.agents);
  await selectManualStep(tester, chosen.id);
  return (workflow: workflow, chosen: chosen);
}

Future<List<WorkflowAgent>> openManualSceneWithChainedAgents(
  WidgetTester tester,
  Random random,
) async {
  final List<WorkflowAgent> agents = await openManualSceneWithAgents(
    tester,
    random,
  );
  for (int index = 1; index < agents.length; index += 1) {
    await connectManualSteps(
      tester,
      plainConnection(agents[index - 1].id, agents[index].id),
    );
  }
  return agents;
}
