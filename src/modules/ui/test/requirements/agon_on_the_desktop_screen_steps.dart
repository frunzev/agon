import 'dart:io';
import 'dart:ui';

import 'package:agent_orchestration/features/main_window/settings/computer_control_section.dart';
import 'package:agent_orchestration/shared/data/models/appearance.dart';
import 'package:agent_orchestration/shared/desktop/agon_pictures.dart';
import 'package:agent_orchestration/shared/theme/app_colors.dart';
import 'package:agent_orchestration/shared/theme/app_palettes.dart';
import 'package:agent_orchestration/shared/widgets/forms/switch_field.dart';
import 'package:flutter/foundation.dart';
import 'package:flutter_test/flutter_test.dart';

import '../shared/desktop/support/picture_colors.dart';
import 'agon_on_the_desktop_ui_world.dart';
import 'gherkin/feature_model.dart';
import 'gherkin/step_pattern.dart';

typedef _NativeButton = ({String file, List<String> placing});

const Map<String, TargetPlatform> _platforms = <String, TargetPlatform>{
  'macOS': TargetPlatform.macOS,
  'Linux': TargetPlatform.linux,
  'Windows': TargetPlatform.windows,
  'Android': TargetPlatform.android,
  'iOS': TargetPlatform.iOS,
};
const Map<TargetPlatform, _NativeButton> _nativeButtons =
    <TargetPlatform, _NativeButton>{
      TargetPlatform.macOS: (
        file: 'macos/Runner/Desktop/RoundButtonPanel.swift',
        placing: <String>[
          'level: .statusBar',
          'visibleFrame.maxX',
          'hasShadow = true',
        ],
      ),
      TargetPlatform.linux: (
        file: 'linux/runner/desktop/floating_window.cc',
        placing: <String>['gtk_window_set_keep_above', 'gtk_window_stick'],
      ),
    };

const Map<String, AppColors> _colorsByAppearance = <String, AppColors>{
  'Light': lightAppColors,
  'Dark': darkAppColors,
};

List<AgonOnTheDesktopStep> listDesktopScreenSteps() {
  return <AgonOnTheDesktopStep>[
    const AgonOnTheDesktopStep(
      pattern: 'the app was just installed',
      handler: _openNewApp,
    ),
    const AgonOnTheDesktopStep(
      pattern: 'the user opens Settings',
      handler: _openSettings,
    ),
    const AgonOnTheDesktopStep(pattern: '{string} is off', handler: _checkOff),
    const AgonOnTheDesktopStep(pattern: '{string} is on', handler: _turnOn),
    const AgonOnTheDesktopStep(
      pattern: 'the user turned it on on {string}',
      handler: _turnOnOnComputer,
    ),
    const AgonOnTheDesktopStep(
      pattern: 'the user opens Settings on {string}',
      handler: _openSettingsOnComputer,
    ),
    const AgonOnTheDesktopStep(
      pattern: '{string} is off on {string}',
      handler: _checkOff,
    ),
    const AgonOnTheDesktopStep(
      pattern: 'no round Agon button is on the screen',
      handler: _checkNoRoundButton,
    ),
    for (final String machine in <String>['computer', 'device'])
      AgonOnTheDesktopStep(
        pattern: 'the app runs on a $machine with {string}',
        handler: _openUnderSystem,
      ),
    for (final String application in <String>['another app', 'Chrome'])
      AgonOnTheDesktopStep(
        pattern: 'the user works in $application',
        handler: _workInAnotherApp,
      ),
    const AgonOnTheDesktopStep(
      pattern: 'a round Agon button is in the top right corner of the screen',
      handler: _checkRoundButton,
    ),
    const AgonOnTheDesktopStep(
      pattern: 'it is on top of the other app',
      handler: _checkNativeButtonStaysOnTop,
    ),
    const AgonOnTheDesktopStep(
      pattern: 'the app turns {string}',
      handler: _chooseAppearance,
    ),
    const AgonOnTheDesktopStep(
      pattern: 'the round Agon button turns {string} too',
      handler: _checkRoundButtonColors,
    ),
    const AgonOnTheDesktopStep(
      pattern: 'Agon moves to a button in Chrome',
      handler: _letAgonMove,
    ),
    const AgonOnTheDesktopStep(
      pattern: "the screen shows Agon's own cursor at that button",
      handler: _checkCursorPlace,
    ),
    const AgonOnTheDesktopStep(
      pattern: "Agon's cursor looks different from the user's cursor",
      handler: _checkCursorLook,
    ),
  ];
}

Future<void> _openNewApp(
  AgonOnTheDesktopWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  await world.openOn(thisComputer);
}

Future<void> _openSettings(
  AgonOnTheDesktopWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  await world.openSettings();
}

Future<void> _checkOff(
  AgonOnTheDesktopWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  await world.openSettings();

  final SwitchToggle shown = world.tester.widget<SwitchToggle>(
    find.byType(SwitchToggle),
  );
  expect(captures.texts.first, controlComputerLabel);
  expect(shown.semanticLabel, controlComputerLabel);
  expect(shown.value, isFalse);
  expect(world.rig.control.isAllowed, isFalse);
}

Future<void> _turnOn(
  AgonOnTheDesktopWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(captures.texts.single, controlComputerLabel);
  await world.openSettings();
  await world.pressControlSwitch();
  await world.windows.settle();
  expect(world.rig.control.isAllowed, isTrue);
}

Future<void> _turnOnOnComputer(
  AgonOnTheDesktopWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  await world.openOn(captures.texts.single);
  await world.openAllowed();
}

Future<void> _openSettingsOnComputer(
  AgonOnTheDesktopWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  await world.openOn(captures.texts.single);
  await world.openSettings();
}

Future<void> _checkNoRoundButton(
  AgonOnTheDesktopWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(world.windows.surface.showsRoundButton, isFalse);
  expect(world.windows.popup, findsNothing);
}

Future<void> _openUnderSystem(
  AgonOnTheDesktopWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  world.platform = _platforms[captures.texts.single]!;
  await world.openOnPlatform();
}

Future<void> _workInAnotherApp(
  AgonOnTheDesktopWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  await world.openAllowed();
  world.showButton(application: 'Chrome', label: 'Flights');
}

Future<void> _checkRoundButton(
  AgonOnTheDesktopWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(world.windows.surface.showsRoundButton, isTrue);
}

Future<void> _checkNativeButtonStaysOnTop(
  AgonOnTheDesktopWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final _NativeButton nativeButton = _nativeButtons[world.platform]!;
  final String nativeCode = File(nativeButton.file).readAsStringSync();
  for (final String placing in nativeButton.placing) {
    expect(nativeCode, contains(placing));
  }
}

Future<void> _chooseAppearance(
  AgonOnTheDesktopWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final Appearance chosen = Appearance.values.singleWhere(
    (Appearance appearance) => appearance.label == captures.texts.single,
  );
  await world.windows.dependencies.appearanceSetting.choose(chosen);
  await world.windows.settle();
}

Future<void> _checkRoundButtonColors(
  AgonOnTheDesktopWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final AppColors colors = _colorsByAppearance[captures.texts.single]!;
  final AgonPictures shown = world.windows.surface.shownPictures!;
  await world.tester.runAsync(() async {
    final Set<Color> shownColors = await listSolidColors(
      await decodePicture(shown.roundButton),
    );
    expect(shownColors, containsAll(<Color>[colors.paper, colors.action]));
  });
}

Future<void> _letAgonMove(
  AgonOnTheDesktopWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  await world.openPopup();
  world
    ..showButton(application: 'Chrome', label: 'Flights')
    ..prepareAgon(<String, Object?>{
      'command': 'move_pointer',
      'x': buttonPlace.horizontal,
      'y': buttonPlace.vertical,
      'purpose': 'ordinary',
    });
  await world.writeInPopup('show me the flights');
}

Future<void> _checkCursorPlace(
  AgonOnTheDesktopWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(world.rig.computer.pointedPlaces.last, buttonPlace);
}

Future<void> _checkCursorLook(
  AgonOnTheDesktopWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final AgonPictures shown = world.windows.surface.shownPictures!;
  await world.tester.runAsync(() async {
    final Set<Color> colors = await listSolidColors(
      await decodePicture(shown.cursor),
    );
    expect(colors, isNotEmpty);
    expect(colors.intersection(userCursorColors), isEmpty);
  });
}
