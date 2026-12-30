import 'package:agent_orchestration/features/tasks/approve_request/workspace_approval_policy_section.dart';
import 'package:agent_orchestration/features/workspaces/create_workspace/workspace_settings_screen.dart';
import 'package:agent_orchestration/shared/data/models/approval.dart';
import 'package:agent_orchestration/shared/presentation/approval_policy_text.dart';
import 'package:flutter_test/flutter_test.dart';

import '../features/main_window/settings/support/start_at_login_harness.dart';
import '../support/gallery/gallery_identifiers.dart';
import '../support/recording_runner_presence.dart';
import 'gherkin/feature_model.dart';
import 'gherkin/scenario_running.dart';
import 'gherkin/step_pattern.dart';
import 'page_ui_steps.dart';
import 'settings_ui_world.dart';

typedef SettingsUiStep = StepDefinition<SettingsUiWorld>;

const List<SettingsUiStep> settingsSteps = <SettingsUiStep>[
  SettingsUiStep(
    pattern: 'the user chose {string} for the agents of {string}',
    handler: _savePolicy,
  ),
  SettingsUiStep(
    pattern: 'the user chooses {string} in the settings of {string}',
    handler: _choosePolicy,
  ),
  SettingsUiStep(
    pattern: 'agents of {string} act without asking',
    handler: _checkActing,
  ),
  SettingsUiStep(
    pattern: 'agents of {string} ask before risky actions',
    handler: _checkAsking,
  ),
  SettingsUiStep(
    pattern: 'this computer runs tasks and the app does not open at login',
    handler: _runTasksWithoutLogin,
  ),
  SettingsUiStep(
    pattern: 'this computer runs tasks and the app opens at login',
    handler: _runTasksFromLogin,
  ),
  SettingsUiStep(pattern: 'this computer runs no tasks', handler: _runNoTasks),
  SettingsUiStep(
    pattern: 'the user opens the settings of this computer',
    handler: _openComputerSettings,
  ),
  SettingsUiStep(
    pattern: 'the user switches start at login in the settings',
    handler: _switchStartAtLogin,
  ),
  SettingsUiStep(
    pattern: 'the app opens at login',
    handler: _checkOpensAtLogin,
  ),
  SettingsUiStep(
    pattern: 'the app does not open at login',
    handler: _checkStaysClosedAtLogin,
  ),
  SettingsUiStep(
    pattern: 'the page does not offer start at login',
    handler: _checkNoLoginChoice,
  ),
];

ApprovalPolicy _findPolicy(String title) {
  return ApprovalPolicy.values.singleWhere(
    (ApprovalPolicy policy) => describeApprovalPolicyTitle(policy) == title,
  );
}

Future<void> _savePolicy(
  SettingsUiWorld world,
  StepCaptures captures,
  DataTable table,
) {
  final [String title, String workspaceName] = captures.texts;
  return world.saveApprovalPolicy(workspaceName, _findPolicy(title));
}

Future<void> _choosePolicy(
  SettingsUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final [String title, String workspaceName] = captures.texts;
  await choosePolicyInSettings(world, workspaceName, _findPolicy(title));
}

Future<void> choosePolicyInSettings(
  SettingsUiWorld world,
  String workspaceName,
  ApprovalPolicy policy,
) async {
  await world.openWorkspaceSettings(workspaceName);
  final Finder choice = find.descendant(
    of: find.byType(WorkspaceApprovalPolicySection),
    matching: find.text(describeApprovalPolicyTitle(policy)),
  );
  await pressOn(world.tester, choice);
}

Future<void> _checkActing(
  SettingsUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(
    world.findWorkspace(captures.texts.single).approvalPolicy,
    ApprovalPolicy.neverAsk,
  );
}

Future<void> _checkAsking(
  SettingsUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(
    world.findWorkspace(captures.texts.single).approvalPolicy,
    ApprovalPolicy.askBeforeRiskyActions,
  );
}

Future<void> _runTasksWithoutLogin(
  SettingsUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  world.useComputer(
    GalleryDeviceIds.oldMacbook,
    RecordedRunnerPresence(isStartAtLoginChosen: false),
  );
}

Future<void> _runTasksFromLogin(
  SettingsUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final RecordedRunnerPresence presence = RecordedRunnerPresence(
    isStartAtLoginChosen: true,
  );
  await presence.loginItem.register();
  world.useComputer(GalleryDeviceIds.oldMacbook, presence);
}

Future<void> _runNoTasks(
  SettingsUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  world.useComputer(
    GalleryDeviceIds.airLaptop,
    RecordedRunnerPresence(isStartAtLoginChosen: false),
  );
}

Future<void> _openComputerSettings(
  SettingsUiWorld world,
  StepCaptures captures,
  DataTable table,
) => world.openTab(SettingsTab.server);

Future<void> _switchStartAtLogin(
  SettingsUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  await world.openTab(SettingsTab.server);
  await tapStartAtLoginToggle(world.tester);
}

Future<void> _checkOpensAtLogin(
  SettingsUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(world.presence.loginItem.isRegistered, isTrue);
  expect(world.presence.choiceStore.isStartAtLoginChosen, isTrue);
}

Future<void> _checkStaysClosedAtLogin(
  SettingsUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(world.presence.loginItem.isRegistered, isFalse);
  expect(world.presence.choiceStore.isStartAtLoginChosen, isFalse);
}

Future<void> _checkNoLoginChoice(
  SettingsUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(findStartAtLoginToggle(), findsNothing);
}
