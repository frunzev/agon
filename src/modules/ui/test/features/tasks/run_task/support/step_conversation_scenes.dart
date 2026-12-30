import 'dart:math';

import 'package:agent_orchestration/features/tasks/run_task/step_conversation.dart';
import 'package:agent_orchestration/features/tasks/run_task/step_conversation_entries.dart';
import 'package:agent_orchestration/shared/data/models/run.dart';

import '../../../../support/random_inputs.dart';
import 'random_step_conversations.dart';

typedef SceneStep = ({
  ConversationScene scene,
  RunStep step,
  List<StepConversationEntry> entries,
});

SceneStep buildRandomSceneStep(Random random) {
  final ConversationScene scene = randomConversationScene(random);
  final RunStep step = pickOne(random, scene.run.steps);
  return (
    scene: scene,
    step: step,
    entries: buildStepConversation(
      run: scene.run,
      step: step,
      messages: scene.messages,
    ),
  );
}

int countIdentical<Element>(List<Element> elements, Element wanted) {
  return elements
      .where((Element element) => identical(element, wanted))
      .length;
}
