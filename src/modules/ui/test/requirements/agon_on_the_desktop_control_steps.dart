import 'package:agent_orchestration/features/agents/talk_with_agon/agon_note.dart';
import 'package:agent_orchestration/features/agents/talk_with_agon/agon_worker.dart';
import 'package:agent_orchestration/features/main_window/settings/computer_control_section.dart';
import 'package:agent_orchestration/shared/bridge/codecs/json_values.dart';
import 'package:agent_orchestration/shared/data/models/agon_action.dart';
import 'package:agent_orchestration/shared/desktop/desktop_control.dart';
import 'package:agent_orchestration/shared/desktop/desktop_step.dart';
import 'package:agent_orchestration/shared/desktop/step_purpose.dart';
import 'package:flutter_test/flutter_test.dart';

import '../shared/desktop/support/random_desktop_steps.dart';
import 'agon_on_the_desktop_actions.dart';
import 'agon_on_the_desktop_decision_steps.dart';
import 'agon_on_the_desktop_private_steps.dart';
import 'agon_on_the_desktop_ui_world.dart';
import 'agon_on_the_desktop_use_steps.dart';
import 'gherkin/feature_model.dart';
import 'gherkin/step_pattern.dart';

const Duration _typingPause = Duration(milliseconds: 100);
const Duration _longAfter = Duration(minutes: 5);
final String _longText = 'Once upon a time. ' * 100;
const List<String> _commandsToTurnItOn = <String>[
  'allow_computer_control',
  'set_agon_controls_this_computer',
  'change_setting',
  'allow',
];
const Map<String, JsonObject> _forbiddenActions = <String, JsonObject>{
  'open Chrome': <String, Object?>{
    'command': 'open_application',
    'name': 'Chrome',
    'purpose': 'ordinary',
  },
  'click in another app': <String, Object?>{
    'command': 'click',
    'x': 320,
    'y': 180,
    'purpose': 'ordinary',
  },
  'type in another app': <String, Object?>{
    'command': 'type_text',
    'text': 'hello',
    'purpose': 'ordinary',
  },
  'take a picture of the screen': lookAtScreen,
};

List<AgonOnTheDesktopStep> listDesktopControlSteps() {
  return <AgonOnTheDesktopStep>[
    for (final MapEntry<String, JsonObject> action
        in _forbiddenActions.entries)
      AgonOnTheDesktopStep(
        pattern: 'Agon tries to ${action.key}',
        handler: _ForbiddenAction(action.value).attempt,
      ),
    const AgonOnTheDesktopStep(
      pattern: 'the app refuses it',
      handler: _checkRefused,
    ),
    const AgonOnTheDesktopStep(
      pattern: 'nothing on the computer changed',
      handler: _checkUntouched,
    ),
    const AgonOnTheDesktopStep(
      pattern: 'Agon is typing in Chrome',
      handler: _startTyping,
    ),
    const AgonOnTheDesktopStep(
      pattern: 'the user turns {string} off',
      handler: _turnSettingOff,
    ),
    const AgonOnTheDesktopStep(
      pattern: 'Agon types nothing more',
      handler: _checkTypingStopped,
    ),
    const AgonOnTheDesktopStep(
      pattern: 'Agon gets no more pictures of the screen',
      handler: _checkNoMorePictures,
    ),
    const AgonOnTheDesktopStep(
      pattern: 'Agon or the agent of a task tries to turn it on',
      handler: _tryToTurnOn,
    ),
    const AgonOnTheDesktopStep(
      pattern: 'it is still off',
      handler: _checkStillOff,
    ),
    ...listDesktopUseSteps(),
    ...listDesktopDecisionSteps(),
    ...listDesktopPrivateSteps(),
  ];
}

final class _ForbiddenAction {
  const _ForbiddenAction(this.command);

  final JsonObject command;

  Future<void> attempt(
    AgonOnTheDesktopWorld world,
    StepCaptures captures,
    DataTable table,
  ) async {
    world.showButton(application: 'Chrome', label: 'Flights');
    await letAgonTryFromFullApp(world, command);
  }
}

Future<void> _checkRefused(
  AgonOnTheDesktopWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final List<AgonResult> results = listResultsToldToAgon(world);
  expect(results, isNotEmpty);
  for (final AgonResult agonResult in results) {
    expect(agonResult.problem, isNotEmpty);
  }
  expect(countPicturesSentToAgon(world), 0);
}

Future<void> _checkUntouched(
  AgonOnTheDesktopWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(world.rig.computer.isUntouched, isTrue);
}

Future<void> _startTyping(
  AgonOnTheDesktopWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  await world.openPopup();
  world.rig.computer
    ..focusedElement = buildElement(application: 'Chrome', label: 'Story')
    ..letTimePass = () => Future<void>.delayed(_typingPause);
  await letAgonDoFromPopup(
    world,
    TypeText(text: _longText, purpose: StepPurpose.ordinary),
  );
  expect(world.rig.computer.readTypedText('Chrome'), isNotEmpty);
}

Future<void> _turnSettingOff(
  AgonOnTheDesktopWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(captures.texts.single, controlComputerLabel);
  await world.openSettings();
  await world.pressControlSwitch();
  expect(world.rig.control.isAllowed, isFalse);
}

Future<void> _checkTypingStopped(
  AgonOnTheDesktopWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final String typedText = world.rig.computer.readTypedText('Chrome');
  await world.tester.pump(_longAfter);

  expect(world.rig.computer.readTypedText('Chrome'), typedText);
  expect(typedText.length, lessThan(_longText.length));
}

Future<void> _checkNoMorePictures(
  AgonOnTheDesktopWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  await letAgonTryFromFullApp(world, lookAtScreen);

  expect(world.rig.computer.pictureCount, 0);
  expect(countPicturesSentToAgon(world), 0);
}

Future<void> _tryToTurnOn(
  AgonOnTheDesktopWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final AgonWorker taskAgentWorker = buildAgonWorker(world);
  for (final String command in _commandsToTurnItOn) {
    await letAgonTryFromFullApp(world, <String, Object?>{
      'command': command,
      'value': 'on',
    });
    final AgonResult taskAgentResult = await taskAgentWorker.carryOut(
      AgonAction(name: command, arguments: const <String, Object?>{}),
      AgonPermission.onlyLooking,
    );
    expect(taskAgentResult.problem, isNotEmpty);
  }
}

Future<void> _checkStillOff(
  AgonOnTheDesktopWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final DesktopControl reopened = await DesktopControl.load(world.rig.store);
  expect(world.rig.control.isAllowed, isFalse);
  expect(reopened.isAllowed, isFalse);
}
