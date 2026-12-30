import 'package:agent_orchestration/shared/chat/microphone_button.dart';
import 'package:agent_orchestration/shared/data/rules/attached_files.dart';
import 'package:agent_orchestration/shared/desktop/desktop_step.dart';
import 'package:agent_orchestration/shared/desktop/step_purpose.dart';
import 'package:flutter_test/flutter_test.dart';

import '../features/agents/talk_with_agon/support/desktop_windows.dart';
import '../support/desktop_step_arguments.dart';
import 'agon_on_the_desktop_ui_world.dart';
import 'gherkin/feature_model.dart';
import 'gherkin/step_pattern.dart';

List<AgonOnTheDesktopStep> listDesktopVoiceSteps() {
  return <AgonOnTheDesktopStep>[
    const AgonOnTheDesktopStep(
      pattern: 'the user says {string} into the microphone',
      handler: _speak,
    ),
    const AgonOnTheDesktopStep(
      pattern: "the chat shows {string} as the user's message",
      handler: _checkMessageInPopup,
    ),
    const AgonOnTheDesktopStep(
      pattern: 'this computer turns the voice into text by itself',
      handler: _checkVoiceHeardHere,
    ),
    const AgonOnTheDesktopStep(
      pattern: 'no recording is sent or kept',
      handler: _checkNoRecording,
    ),
  ];
}

Future<void> _speak(
  AgonOnTheDesktopWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  await world.openPopup();
  world.prepareAgon(
    writeStepAsAgon(
      const OpenApplication(name: 'Chrome', purpose: StepPurpose.ordinary),
    ),
  );
  await world.tester.tap(
    find.descendant(
      of: world.windows.popup,
      matching: find.byTooltip(speakLabel),
    ),
  );
  await world.tester.pump();
  world.windows.voice.hear(captures.texts.single);
  await world.tester.pump(silenceBeforeSending);
  await world.windows.settle();
}

Future<void> _checkMessageInPopup(
  AgonOnTheDesktopWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(
    findInAgonChat(world.windows.popup, captures.texts.single),
    findsOneWidget,
  );
}

Future<void> _checkVoiceHeardHere(
  AgonOnTheDesktopWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(world.windows.voice.startCount, 1);
}

Future<void> _checkNoRecording(
  AgonOnTheDesktopWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(world.windows.voice.isListening, isFalse);
  for (final String received in world.windows.agon.receivedMessages) {
    expect(readAttachedFiles(received).files, isEmpty);
  }
}
