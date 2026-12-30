import 'package:agent_orchestration/shared/presentation/run_text.dart';
import 'package:flutter_test/flutter_test.dart';

import '../features/main_window/settings/support/protected_files_section_harness.dart';
import '../support/rules/default_protected_patterns.dart';
import '../support/rules/protected_patterns.dart';
import 'gherkin/feature_model.dart';
import 'gherkin/scenario_running.dart';
import 'gherkin/step_pattern.dart';
import 'hidden_files_ui_world.dart';

typedef HiddenFilesUiStep = StepDefinition<HiddenFilesUiWorld>;

const List<HiddenFilesUiStep> hiddenFilesSteps = <HiddenFilesUiStep>[
  HiddenFilesUiStep(
    pattern: 'the user opened the hidden files in Settings',
    handler: _openHiddenFiles,
  ),
  HiddenFilesUiStep(pattern: 'the user adds {string}', handler: _addPattern),
  HiddenFilesUiStep(
    pattern: '{string} is in the list',
    handler: _checkIsListed,
  ),
  HiddenFilesUiStep(
    pattern: 'the field for the next pattern is empty',
    handler: _checkFieldIsEmpty,
  ),
  HiddenFilesUiStep(
    pattern: '{string} is in the hidden files',
    handler: _hidePattern,
  ),
  HiddenFilesUiStep(
    pattern: 'the user removes {string}',
    handler: _removePattern,
  ),
  HiddenFilesUiStep(
    pattern: '{string} is no longer in the list',
    handler: _checkIsNotListed,
  ),
  HiddenFilesUiStep(
    pattern: 'the user removed a default pattern and added {string}',
    handler: _changeTheDefaults,
  ),
  HiddenFilesUiStep(
    pattern: 'the user resets the hidden files to the defaults',
    handler: _resetToDefaults,
  ),
  HiddenFilesUiStep(
    pattern: 'the list shows exactly the default patterns',
    handler: _checkOnlyDefaults,
  ),
  HiddenFilesUiStep(
    pattern: 'the app says why {string} cannot be used',
    handler: _checkRefusal,
  ),
  HiddenFilesUiStep(
    pattern: 'the list does not change',
    handler: _checkUnchanged,
  ),
];

Future<void> _openHiddenFiles(
  HiddenFilesUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  await world.openHiddenFiles();
}

Future<void> _addPattern(
  HiddenFilesUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  await world.addPattern(captures.texts.single);
}

Future<void> _checkIsListed(
  HiddenFilesUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final String pattern = captures.texts.single;
  expect(world.savedPatterns, contains(pattern));
  expect(world.findPattern(pattern), findsOneWidget);
}

Future<void> _checkFieldIsEmpty(
  HiddenFilesUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(readPatternEntry(world.tester), isEmpty);
}

Future<void> _hidePattern(
  HiddenFilesUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  await world.hidePattern(captures.texts.single);
  await world.openHiddenFiles();
}

Future<void> _removePattern(
  HiddenFilesUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  await world.removePattern(captures.texts.single);
}

Future<void> _checkIsNotListed(
  HiddenFilesUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final String pattern = captures.texts.single;
  expect(world.savedPatterns, isNot(contains(pattern)));
  expect(world.findPattern(pattern), findsNothing);
}

Future<void> _changeTheDefaults(
  HiddenFilesUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  await world.openHiddenFiles();
  await world.removePattern(defaultProtectedPatterns.first);
  await world.addPattern(captures.texts.single);
}

Future<void> _resetToDefaults(
  HiddenFilesUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  await tapPatternButton(world.tester, findPatternButton(resetPatternsLabel));
}

Future<void> _checkOnlyDefaults(
  HiddenFilesUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(world.savedPatterns, defaultProtectedPatterns);
  expect(findRemoveButtons(), findsNWidgets(defaultProtectedPatterns.length));
  for (final String pattern in defaultProtectedPatterns) {
    expect(world.findPattern(pattern), findsOneWidget);
  }
}

Future<void> _checkRefusal(
  HiddenFilesUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final String? reason = describeProtectedFilesProblem(captures.texts);
  expect(reason, isNotNull);
  expect(readShownProblem(world.tester), capitalizeFirstLetter(reason!));
}

Future<void> _checkUnchanged(
  HiddenFilesUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(world.savedPatterns, world.patternsBeforeAdding);
  expect(
    findRemoveButtons(),
    findsNWidgets(world.patternsBeforeAdding.length),
  );
}
