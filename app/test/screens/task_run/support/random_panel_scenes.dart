import 'dart:math';

import 'package:agent_orchestration/data/gallery/gallery_devices.dart';
import 'package:agent_orchestration/data/models/conversation.dart';
import 'package:agent_orchestration/data/models/device.dart';
import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/data/models/run.dart';
import 'package:agent_orchestration/data/models/runner.dart';
import 'package:agent_orchestration/presentation/device_names.dart';
import 'package:agent_orchestration/screens/shared/action_refusal.dart';
import 'package:agent_orchestration/screens/task_run/run_conversation_panel.dart';

import '../../../support/random_inputs.dart';
import '../../../support/run_copies.dart';
import 'random_step_conversations.dart';
import 'timed_run_steps.dart';

export '../../../support/run_copies.dart' show placeStepOnRunner;

const String unassignedRunnerName = 'Agent';
const DeviceId unknownRunnerDevice = DeviceId('device-nobody-paired');

final DeviceNames galleryRunnerNames = DeviceNames(galleryDevices);

Future<ActionOutcome> acceptSentMessage(String text) async {
  return ActionOutcome.done;
}

Run replaceRunSteps(Run run, List<RunStep> steps, RunStatus status) {
  return copyRunWith(
    run,
    id: run.id,
    taskId: run.taskId,
    number: run.number,
    status: status,
    steps: steps,
    chat: run.chat,
  );
}

typedef PanelScene = ({
  Run run,
  RunStep shownStep,
  Conversation conversation,
  Device thisDevice,
});

PanelScene randomPanelScene(Random random) {
  final ConversationScene scene = randomConversationScene(random);
  final Device thisDevice = pickOne(random, galleryDevices);
  final DeviceId? runner = pickOne(random, <DeviceId?>[
    null,
    thisDevice.id,
    pickOne(random, galleryDevices).id,
  ]);
  final int shownIndex = random.nextInt(scene.run.steps.length);
  final List<RunStep> steps = <RunStep>[
    for (int index = 0; index < scene.run.steps.length; index += 1)
      if (index == shownIndex)
        placeStepOnRunner(scene.run.steps[index], runner)
      else
        scene.run.steps[index],
  ];
  final Run run = replaceRunSteps(scene.run, steps, randomRunStatus(random));
  final Conversation conversation = Conversation(
    runId: run.id,
    messages: scene.messages,
    link: pickOne(random, RunnerLink.values),
    linkLostAt: random.nextBool() ? null : timelineStart,
    agentActivity: pickOne(random, AgentActivity.values),
  );
  return (
    run: run,
    shownStep: run.steps[shownIndex],
    conversation: conversation,
    thisDevice: thisDevice,
  );
}

RunConversationPanel buildRunConversationPanel(PanelScene scene) {
  return RunConversationPanel(
    run: scene.run,
    shownStep: scene.shownStep,
    conversation: scene.conversation,
    runnerName: describeStepRunnerName(
      step: scene.shownStep,
      deviceNames: galleryRunnerNames,
    ),
    onSend: acceptSentMessage,
  );
}
