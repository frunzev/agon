import 'package:agent_orchestration/features/tasks/use_terminal/terminal_field.dart';
import 'package:agent_orchestration/features/tasks/use_terminal/terminal_keys.dart';
import 'package:flutter/foundation.dart';
import 'package:flutter/services.dart';
import 'package:flutter_test/flutter_test.dart';

import '../support/app_harness.dart';
import '../support/watched_terminals.dart';
import 'gherkin/feature_model.dart';
import 'gherkin/step_pattern.dart';
import 'runners_ui_dependencies.dart';
import 'terminal_ui_steps.dart';
import 'terminal_ui_world.dart';

const List<TerminalUiStep> terminalTypingSteps = <TerminalUiStep>[
  TerminalUiStep(
    pattern: 'the user types {string} and Enter on a busy Linux computer',
    handler: _typeOnBusyComputer,
  ),
  TerminalUiStep(
    pattern: 'the terminal of {string} gets {string} before Enter',
    handler: _checkWholeCommand,
  ),
];

Future<void> _typeOnBusyComputer(
  TerminalUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final WidgetTester tester = world.tester;
  debugDefaultTargetPlatformOverride = TargetPlatform.linux;
  try {
    await tester.sendKeyEvent(LogicalKeyboardKey.enter);
  } finally {
    debugDefaultTargetPlatformOverride = null;
  }
  tester.testTextInput.enterText('$erasableMark${captures.texts.single}');
  tester.testTextInput.enterText('$erasableMark\n');
  await pumpFrames(tester);
}

Future<void> _checkWholeCommand(
  TerminalUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final [String runnerName, String command] = captures.texts;
  final WatchedTerminal terminal = world.terminals.openTerminals.single;
  expect(terminal.place.runnerId, identifyScenarioRunnerDevice(runnerName));
  expect(terminal.typedKeys, '$command$enterSequence');
}
