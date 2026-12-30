import 'dart:math';

import 'package:agent_orchestration/features/workflows/design_workflow/diagram_nodes.dart';
import 'package:agent_orchestration/shared/data/models/agent_kind.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/step_kind.dart';

import '../../../../shared/bridge/support/hostile_texts.dart';
import '../../../../support/random_inputs.dart';
import '../../../../support/random_workflows.dart';

const int _longTextRepeats = 12;

String _randomNodeText(Random random) {
  final String text = randomText(random);
  return pickOne(random, <String>[
    text,
    randomHostileText(random),
    List<String>.filled(_longTextRepeats, 'ünïcødé-$text').join(),
  ]);
}

DiagramNode randomDiagramNode(Random random) {
  final StepKind stepKind = pickOne(random, StepKind.values);
  return DiagramNode(
    stepId: WorkflowAgentId(randomText(random)),
    position: randomCanvasPosition(random),
    agent: stepKind == StepKind.person
        ? null
        : pickOne(random, <AgentKind?>[null, ...AgentKind.values]),
    kindText: _randomNodeText(random),
    name: _randomNodeText(random),
    targetText: random.nextBool() ? null : _randomNodeText(random),
    stepKind: stepKind,
    isSelected: random.nextBool(),
    isBeingAdded: random.nextBool(),
  );
}
