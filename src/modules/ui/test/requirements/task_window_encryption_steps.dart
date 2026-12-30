import 'package:agent_orchestration/features/workspaces/create_workspace/workspace_settings_screen.dart';
import 'package:flutter_test/flutter_test.dart';

import '../features/main_window/settings/support/settings_screen_harness.dart';
import 'gherkin/feature_model.dart';
import 'gherkin/step_pattern.dart';
import 'task_window_page_steps.dart';
import 'task_window_ui_world.dart';

final RegExp _encryptionWord = RegExp('encrypt', caseSensitive: false);

const List<TaskWindowUiStep> taskWindowEncryptionSteps = <TaskWindowUiStep>[
  TaskWindowUiStep(
    pattern: 'the chat does not mention encryption',
    handler: _checkNoEncryptionWord,
  ),
  TaskWindowUiStep(
    pattern: 'the user opens the tab {string} of the settings',
    handler: _openSettingsTab,
  ),
];

Future<void> _checkNoEncryptionWord(
  TaskWindowUiWorld world,
  StepCaptures captures,
  DataTable table,
) async => expectNoEncryptionWord();

void expectNoEncryptionWord() {
  expect(
    find.textContaining(_encryptionWord, findRichText: true),
    findsNothing,
  );
}

Future<void> _openSettingsTab(
  TaskWindowUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final SettingsTab tab = SettingsTab.values.singleWhere(
    (SettingsTab tab) => tab.label == captures.texts.single,
  );

  await world.app.openApp(settingsRoute);
  await selectSettingsTab(world.tester, tab);
}
