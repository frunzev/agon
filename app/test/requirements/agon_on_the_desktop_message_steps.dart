import 'package:flutter_test/flutter_test.dart';

import '../support/chat_composer_harness.dart';
import 'agon_on_the_desktop_ui_world.dart';
import 'gherkin/feature_model.dart';
import 'gherkin/step_pattern.dart';

const List<AgonOnTheDesktopStep> desktopMessageSteps = <AgonOnTheDesktopStep>[
  AgonOnTheDesktopStep(
    pattern: 'the user typed {string} and added {string} in the popup chat',
    handler: _startMessage,
  ),
  AgonOnTheDesktopStep(
    pattern: 'the user opens the popup chat again',
    handler: _openPopupAgain,
  ),
  AgonOnTheDesktopStep(
    pattern: 'its message box still holds {string} and {string}',
    handler: _checkStartedMessage,
  ),
];

Future<void> _startMessage(
  AgonOnTheDesktopWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final [String message, String fileName] = captures.texts;
  await world.openPopup();
  await world.tester.enterText(
    find.descendant(of: world.windows.popup, matching: findComposerField()),
    message,
  );
  await world.windows.addPopupFiles(<String>[fileName]);
}

Future<void> _openPopupAgain(
  AgonOnTheDesktopWorld world,
  StepCaptures captures,
  DataTable table,
) => world.openPopup();

Future<void> _checkStartedMessage(
  AgonOnTheDesktopWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final [String message, String fileName] = captures.texts;
  expect(
    find.descendant(of: world.windows.popup, matching: find.text(message)),
    findsOneWidget,
  );
  expect(world.windows.listPopupFiles(), <String>[fileName]);
}
