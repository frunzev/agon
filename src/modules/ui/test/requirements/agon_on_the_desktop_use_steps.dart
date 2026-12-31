import 'package:agent_orchestration/shared/bridge/codecs/json_values.dart';
import 'package:agent_orchestration/shared/desktop/desktop_step.dart';
import 'package:agent_orchestration/shared/desktop/screen_point.dart';
import 'package:agent_orchestration/shared/desktop/step_purpose.dart';
import 'package:flutter_test/flutter_test.dart';

import '../support/desktop_step_arguments.dart';
import 'agon_on_the_desktop_actions.dart';
import 'agon_on_the_desktop_ui_world.dart';
import 'gherkin/feature_model.dart';
import 'gherkin/step_pattern.dart';

const String _searchText = 'flights';
const Duration _shortTime = Duration(milliseconds: 100);
const int _mostShortWaits = 200;
const Duration _touchTime = Duration(seconds: 1);

List<AgonOnTheDesktopStep> listDesktopUseSteps() {
  return const <AgonOnTheDesktopStep>[
    AgonOnTheDesktopStep(
      pattern: 'the user tells Agon {string}',
      handler: _tellAgonToSearch,
    ),
    AgonOnTheDesktopStep(
      pattern: 'Agon opens Chrome',
      handler: _checkChromeOpened,
    ),
    AgonOnTheDesktopStep(
      pattern: 'Agon clicks and types in Chrome until the search is done',
      handler: _checkSearchDone,
    ),
    AgonOnTheDesktopStep(
      pattern: '{string} is on the screen',
      handler: _showApplication,
    ),
    AgonOnTheDesktopStep(
      pattern: 'the user tells Agon to write {string} in {string}',
      handler: _tellAgonToWrite,
    ),
    AgonOnTheDesktopStep(
      pattern: 'Agon clicks into {string}',
      handler: _checkClickedInto,
    ),
    AgonOnTheDesktopStep(
      pattern: '{string} shows {string}',
      handler: _checkShownText,
    ),
    AgonOnTheDesktopStep(
      pattern: 'Agon clicks {string} in Chrome',
      handler: _letAgonClickSlowly,
    ),
    AgonOnTheDesktopStep(
      pattern: 'the popup chat shows {string} until it is done',
      handler: _checkActivity,
    ),
  ];
}

Future<void> _tellAgonToSearch(
  AgonOnTheDesktopWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  await world.openPopup();
  world.showButton(application: 'Chrome', label: 'Address and search bar');
  prepareAgonAnswer(world, <JsonObject>[
    writeStepAsAgon(
      const OpenApplication(name: 'Chrome', purpose: StepPurpose.ordinary),
    ),
    lookAtScreen,
  ]);
  prepareAgonAnswer(world, <JsonObject>[
    writeStepAsAgon(
      const Click(point: buttonPlace, purpose: StepPurpose.ordinary),
    ),
    writeStepAsAgon(
      const TypeText(text: _searchText, purpose: StepPurpose.ordinary),
    ),
    writeStepAsAgon(
      PressKeys(keys: const <String>['enter'], purpose: StepPurpose.ordinary),
    ),
    lookAtScreen,
  ]);
  await world.writeInPopup(captures.texts.single);
}

Future<void> _checkChromeOpened(
  AgonOnTheDesktopWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(world.rig.computer.openedApplications, <String>['Chrome']);
}

Future<void> _checkSearchDone(
  AgonOnTheDesktopWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(world.rig.computer.clickedPlaces, <ScreenPoint>[buttonPlace]);
  expect(world.rig.computer.readTypedText('Chrome'), _searchText);
  expect(world.rig.computer.pressedKeys, <List<String>>[
    <String>['enter'],
  ]);
  expect(countPicturesSentToAgon(world), 2);
}

Future<void> _showApplication(
  AgonOnTheDesktopWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  await world.openPopup();
  world.showButton(application: captures.texts.single, label: 'Text');
}

Future<void> _tellAgonToWrite(
  AgonOnTheDesktopWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final [String text, String application] = captures.texts;
  prepareAgonAnswer(world, <JsonObject>[
    writeStepAsAgon(
      const Click(point: buttonPlace, purpose: StepPurpose.ordinary),
    ),
    writeStepAsAgon(TypeText(text: text, purpose: StepPurpose.ordinary)),
  ]);
  await world.writeInPopup('write $text in $application');
}

Future<void> _checkClickedInto(
  AgonOnTheDesktopWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(world.rig.computer.clickedPlaces, <ScreenPoint>[buttonPlace]);
  expect(
    world.rig.computer.focusedElement?.application,
    captures.texts.single,
  );
}

Future<void> _passTouchTime() => Future<void>.delayed(_touchTime);

Future<void> _letAgonClickSlowly(
  AgonOnTheDesktopWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  await world.openPopup();
  world
    ..showButton(application: 'Chrome', label: captures.texts.single)
    ..rig.computer.letTimePass = _passTouchTime;
  await letAgonDoFromPopup(
    world,
    const Click(point: buttonPlace, purpose: StepPurpose.ordinary),
  );
}

Future<void> _checkActivity(
  AgonOnTheDesktopWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final Finder activity = find.descendant(
    of: world.windows.popup,
    matching: find.text(captures.texts.single),
  );
  for (
    int wait = 0;
    wait < _mostShortWaits && world.rig.computer.clickedPlaces.isEmpty;
    wait += 1
  ) {
    await world.tester.pump(_shortTime);
  }
  expect(activity, findsOneWidget);

  await world.tester.pump(_touchTime);
  await world.tester.pump();
  expect(activity, findsNothing);
}

Future<void> _checkShownText(
  AgonOnTheDesktopWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final [String application, String text] = captures.texts;
  expect(world.rig.computer.readTypedText(application), text);
}
