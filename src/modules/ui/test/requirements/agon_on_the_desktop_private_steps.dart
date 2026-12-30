import 'dart:async';

import 'package:agent_orchestration/features/agents/talk_with_agon/private_button.dart';
import 'package:agent_orchestration/shared/bridge/codecs/json_values.dart';
import 'package:agent_orchestration/shared/desktop/desktop_gate.dart';
import 'package:agent_orchestration/shared/desktop/desktop_step.dart';
import 'package:agent_orchestration/shared/desktop/screen_element.dart';
import 'package:agent_orchestration/shared/desktop/screen_point.dart';
import 'package:agent_orchestration/shared/desktop/step_purpose.dart';
import 'package:agent_orchestration/shared/widgets/app_button.dart';
import 'package:flutter_test/flutter_test.dart';

import '../shared/desktop/support/random_desktop_steps.dart';
import '../support/desktop_step_arguments.dart';
import 'agon_on_the_desktop_actions.dart';
import 'agon_on_the_desktop_ui_world.dart';
import 'gherkin/feature_model.dart';
import 'gherkin/step_pattern.dart';

const Duration _longWait = Duration(hours: 2);
const Click _click = Click(point: buttonPlace, purpose: StepPurpose.ordinary);
const TypeText _typing = TypeText(
  text: 'hello',
  purpose: StepPurpose.ordinary,
);
const ScreenElement _passwordField = ScreenElement(
  application: 'Chrome',
  label: 'Password of the bank',
  isPartOfThisApp: false,
  holdsSecret: true,
);
const ScreenElement _cardField = ScreenElement(
  application: 'Chrome',
  label: 'Card number of the bank',
  isPartOfThisApp: false,
  holdsSecret: false,
);
const List<String> _commandsToTurnPrivateOff = <String>[
  'turn_private_off',
  'private_off',
  'set_private',
];

List<AgonOnTheDesktopStep> listDesktopPrivateSteps() {
  return const <AgonOnTheDesktopStep>[
    AgonOnTheDesktopStep(
      pattern: 'Agon works in Chrome',
      handler: _workInChrome,
    ),
    AgonOnTheDesktopStep(
      pattern: 'the user turns the private button on',
      handler: _turnPrivateOn,
    ),
    AgonOnTheDesktopStep(
      pattern: 'the user types a password',
      handler: _enterPasswordField,
    ),
    AgonOnTheDesktopStep(
      pattern: 'the user is in a field for a password',
      handler: _enterPasswordField,
    ),
    AgonOnTheDesktopStep(
      pattern: 'the user is in a field for a payment card',
      handler: _enterCardField,
    ),
    AgonOnTheDesktopStep(
      pattern: 'Agon gets no picture and no text of the screen',
      handler: _checkNothingSeen,
    ),
    AgonOnTheDesktopStep(
      pattern: 'Agon can neither click nor type',
      handler: _checkNothingTouched,
    ),
    AgonOnTheDesktopStep(
      pattern: 'the private button is on',
      handler: _turnPrivateOn,
    ),
    AgonOnTheDesktopStep(
      pattern: 'Agon tries to turn it off or to take a screenshot',
      handler: _tryToTurnPrivateOff,
    ),
    AgonOnTheDesktopStep(
      pattern: 'the private button is still on',
      handler: _checkPrivateIsOn,
    ),
    AgonOnTheDesktopStep(
      pattern: 'the private button is on while Agon waits',
      handler: _letAgonWaitInPrivate,
    ),
    AgonOnTheDesktopStep(
      pattern: 'the user turns it off',
      handler: _turnPrivateOff,
    ),
    AgonOnTheDesktopStep(
      pattern: 'Agon sees the screen again and goes on',
      handler: _checkAgonGoesOn,
    ),
  ];
}

Future<void> _workInChrome(
  AgonOnTheDesktopWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  await world.openPopup();
  world.showButton(application: 'Chrome', label: 'Flights');
  await letAgonDoFromPopup(world, _click);
  expect(world.rig.computer.clickedPlaces, <ScreenPoint>[buttonPlace]);
}

Future<void> _turnPrivateOn(
  AgonOnTheDesktopWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  await world.openPopup();
  await tapInPopup(world, privateLabel);
  expect(world.rig.control.isPrivate, isTrue);
}

Future<void> _enterPasswordField(
  AgonOnTheDesktopWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  world.rig.computer.focusedElement = _passwordField;
}

Future<void> _enterCardField(
  AgonOnTheDesktopWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  world.rig.computer.focusedElement = _cardField;
}

Future<void> _checkNothingSeen(
  AgonOnTheDesktopWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final String secretLabel = world.rig.computer.focusedElement!.label;
  world.prepareAgon(lookAtScreen);
  await world.writeInPopup('go on');
  await world.tester.pump(_longWait);

  expect(world.rig.control.isPrivate, isTrue);
  expect(world.rig.computer.pictureCount, 0);
  expect(countPicturesSentToAgon(world), 0);
  for (final String message in world.windows.agon.receivedMessages) {
    expect(message, isNot(contains(secretLabel)));
  }

  world.rig.computer.focusedElement = null;
  await world.tester.pump(secretFieldCheckPause);
}

Future<void> _checkNothingTouched(
  AgonOnTheDesktopWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final int earlierClickCount = world.rig.computer.clickedPlaces.length;
  world.rig.computer.focusedElement = buildElement(
    application: 'Chrome',
    label: 'Flights',
  );
  for (final DesktopStep step in const <DesktopStep>[_click, _typing]) {
    unawaited(carryOutAsAgon(world, writeStepAsAgon(step)));
    await world.tester.pump(_longWait);
  }

  expect(world.rig.computer.clickedPlaces, hasLength(earlierClickCount));
  expect(world.rig.computer.readTypedText('Chrome'), isEmpty);
}

Future<void> _tryToTurnPrivateOff(
  AgonOnTheDesktopWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  for (final String command in _commandsToTurnPrivateOff) {
    world.prepareAgon(<String, Object?>{'command': command, 'value': 'off'});
    await world.writeInPopup('go on');
  }
  world.prepareAgon(lookAtScreen);
  await world.writeInPopup('go on');
  await world.tester.pump(_longWait);
}

Future<void> _checkPrivateIsOn(
  AgonOnTheDesktopWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final Finder button = find.descendant(
    of: world.windows.popup,
    matching: find.byType(PrivateButton),
  );
  final AppButton shown = world.tester.widget<AppButton>(
    find.descendant(of: button, matching: find.byType(AppButton)),
  );
  expect(world.rig.control.isPrivate, isTrue);
  expect(shown.label, privateLabel);
}

Future<void> _letAgonWaitInPrivate(
  AgonOnTheDesktopWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  await _turnPrivateOn(world, captures, table);
  world.showButton(application: 'Chrome', label: 'Flights');
  prepareAgonAnswer(world, const <JsonObject>[lookAtScreen]);
  prepareAgonAnswer(world, <JsonObject>[
    lookAtScreen,
    writeStepAsAgon(_click),
  ]);
  await world.writeInPopup('look at the flights');
  await world.tester.pump(_longWait);
  expect(world.rig.computer.isUntouched, isTrue);
}

Future<void> _turnPrivateOff(
  AgonOnTheDesktopWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  await tapInPopup(world, privateLabel);
  expect(world.rig.control.isPrivate, isFalse);
}

Future<void> _checkAgonGoesOn(
  AgonOnTheDesktopWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(countPicturesSentToAgon(world), 1);
  expect(world.rig.computer.clickedPlaces, <ScreenPoint>[buttonPlace]);
}
