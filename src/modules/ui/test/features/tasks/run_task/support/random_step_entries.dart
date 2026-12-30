import 'dart:math';

import 'package:agent_orchestration/features/tasks/run_task/step_conversation.dart';
import 'package:agent_orchestration/features/tasks/run_task/step_conversation_entries.dart';
import 'package:agent_orchestration/shared/data/models/run.dart';

import '../../../../support/random_inputs.dart';
import 'random_step_conversations.dart';

List<StepConversationEntry> randomStepEntries(Random random) {
  final ConversationScene scene = randomConversationScene(random);
  final RunStep step = pickOne(random, scene.run.steps);
  return buildStepConversation(
    run: scene.run,
    step: step,
    messages: scene.messages,
  );
}
