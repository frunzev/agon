import 'package:agent_orchestration/shared/chat/chat_composer.dart';
import 'package:agent_orchestration/shared/data/models/agent_subscription.dart';
import 'package:agent_orchestration/shared/data/models/run.dart';
import 'package:agent_orchestration/shared/data/models/runner.dart';
import 'package:agent_orchestration/shared/presentation/message_box_notes.dart';
import 'package:flutter_test/flutter_test.dart';

import '../support/chat_composer_harness.dart';
import '../support/gallery/gallery_identifiers.dart';
import '../support/gallery/gallery_runners.dart';
import 'agent_choice_ui_dependencies.dart';
import 'gherkin/feature_model.dart';
import 'gherkin/step_pattern.dart';
import 'task_window_page_steps.dart';
import 'task_window_ui_world.dart';

const List<TaskWindowUiStep> taskWindowHandoverSteps = <TaskWindowUiStep>[
  TaskWindowUiStep(
    pattern: 'the computer of {string} also has {string}',
    handler: _checkComputerHas,
  ),
  TaskWindowUiStep(
    pattern: 'the message box says that {string} takes over',
    handler: _checkTakeoverNote,
  ),
  TaskWindowUiStep(
    pattern: 'the next message {string} goes to {string}',
    handler: _checkNextMessageGoesTo,
  ),
];

Future<void> _checkComputerHas(
  TaskWindowUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final Runner computer = galleryRunners.singleWhere(
    (Runner runner) => runner.deviceId == GalleryDeviceIds.officeServer,
  );
  expect(computer.canRun(findSubscriptionNamed(captures.texts.last)), isTrue);
}

Future<void> _checkTakeoverNote(
  TaskWindowUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(
    find.descendant(
      of: find.byType(ChatComposer),
      matching: find.text(describeTakeover(captures.texts.single)),
    ),
    findsOneWidget,
  );
}

Future<void> _checkNextMessageGoesTo(
  TaskWindowUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final [String text, String agentName] = captures.texts;
  await world.tester.enterText(findComposerField(), text);
  await world.tester.pump();
  await tapSendButton(world.tester);

  final ChatMessage sent = world.dependencies.chatRepository
      .findConversation(world.openedRun.id)
      .messages
      .last;
  final AgentSubscription? asked = sent.choice?.subscription;
  expect(sent.text, text);
  expect(asked, findSubscriptionNamed(agentName));
}
