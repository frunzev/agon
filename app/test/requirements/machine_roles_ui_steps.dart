import 'package:agent_orchestration/data/fakes.dart';
import 'package:agent_orchestration/data/models/device.dart';
import 'package:agent_orchestration/presentation/device_text.dart';
import 'package:agent_orchestration/screens/runners/runner_detail_screen.dart';
import 'package:agent_orchestration/screens/setup.dart';
import 'package:agent_orchestration/screens/tasks/tasks_screen.dart';
import 'package:agent_orchestration/shell/app_route.dart';
import 'package:agent_orchestration/shell/app_section.dart';
import 'package:agent_orchestration/startup/first_setup_route.dart';
import 'package:flutter/foundation.dart';
import 'package:flutter_test/flutter_test.dart';

import '../support/app_harness.dart';
import '../support/form_finders.dart';
import 'bound_features.dart';
import 'gherkin/feature_model.dart';
import 'gherkin/requirement_files.dart';
import 'gherkin/scenario_running.dart';
import 'gherkin/step_pattern.dart';
import 'gherkin/tag_selection.dart';
import 'machine_roles_change_steps.dart';
import 'machine_roles_devices_steps.dart';
import 'machine_roles_ui_dependencies.dart';
import 'machine_roles_ui_world.dart';

typedef MachineRolesUiStep = StepDefinition<MachineRolesUiWorld>;

const TargetPlatform _computerPlatform = TargetPlatform.macOS;
const TargetPlatform _phonePlatform = TargetPlatform.iOS;
const String _roleQuestionStart = 'How will this';
const String _pairingCode = '4F7-K2Q';
const String _tasksSectionLabel = 'Tasks';
const String _approvalsSectionLabel = 'Approvals';

Scenario findMachineRolesUiScenario(String scenarioName) {
  final Feature feature = loadRequirementFeature(machineRolesFeatureFile);
  for (final Scenario scenario in selectTaggedScenarios(feature, uiTag)) {
    if (scenario.name == scenarioName) {
      return scenario;
    }
  }
  throw StateError('$machineRolesFeatureFile has no $uiTag "$scenarioName"');
}

List<MachineRolesUiStep> listMachineRolesUiSteps() {
  return const <MachineRolesUiStep>[
    ...machineRolesChangeSteps,
    ...machineRolesDevicesSteps,
    MachineRolesUiStep(
      pattern: 'the app was just installed on {string}',
      handler: _installOnComputer,
    ),
    MachineRolesUiStep(
      pattern: 'the app was just installed on a phone',
      handler: _installOnPhone,
    ),
    MachineRolesUiStep(
      pattern: 'the user opens it for the first time',
      handler: _openForFirstTime,
    ),
    MachineRolesUiStep(
      pattern: 'the app asks to choose {string}, {string} or {string}',
      handler: _checkRoleQuestion,
    ),
    MachineRolesUiStep(
      pattern: 'the phone is set up as a client without asking',
      handler: _checkPhoneSetUpAsClient,
    ),
    MachineRolesUiStep(
      pattern: '{string} is paired as {string}',
      handler: _pairMachine,
    ),
    MachineRolesUiStep(
      pattern: 'the user opens the app on {string}',
      handler: _openAppOnMachine,
    ),
    MachineRolesUiStep(
      pattern: '{string} shows tasks and approvals',
      handler: _checkTasksAndApprovalsShown,
    ),
    MachineRolesUiStep(
      pattern: '{string} shows only its runner status',
      handler: _checkOnlyRunnerStatusShown,
    ),
  ];
}

Future<void> _installOnComputer(
  MachineRolesUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  debugDefaultTargetPlatformOverride = _computerPlatform;
}

Future<void> _installOnPhone(
  MachineRolesUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  debugDefaultTargetPlatformOverride = _phonePlatform;
}

Future<void> _openForFirstTime(
  MachineRolesUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final TargetPlatform platform = defaultTargetPlatform;
  final bool isPhone = platform == _phonePlatform;
  await pumpApp(
    world.tester,
    size: isPhone ? phoneSize : desktopSize,
    route: chooseFirstSetupRoute(platform),
    dependencies: buildGalleryDependencies(),
  );
}

Future<void> _checkRoleQuestion(
  MachineRolesUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(find.textContaining(_roleQuestionStart), findsOneWidget);
  for (final String roleWord in captures.texts) {
    final String choiceTitle = describeSetupRoleChoice(
      role: convertRoleWord(roleWord),
      deviceKind: describeThisDeviceKind(defaultTargetPlatform),
    ).title;
    expect(find.text(choiceTitle), findsOneWidget, reason: roleWord);
  }
}

Future<void> _checkPhoneSetUpAsClient(
  MachineRolesUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final WidgetTester tester = world.tester;
  final String deviceKind = describeThisDeviceKind(defaultTargetPlatform);
  expect(find.textContaining(_roleQuestionStart), findsNothing);

  await enterFieldText(tester, label: 'Pairing code', text: _pairingCode);
  await tapVisible(tester, find.text('Pair this $deviceKind'));
  await pumpFrames(tester);

  final String clientArticle = describeRoleWithArticle(DeviceRole.client);
  expect(find.text('This $deviceKind is now $clientArticle'), findsOneWidget);
}

Future<void> _pairMachine(
  MachineRolesUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  world.pairMachine(
    name: captures.texts[0],
    role: convertRoleWord(captures.texts[1]),
  );
}

Future<void> _openAppOnMachine(
  MachineRolesUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final PairedMachine machine = world.pairedMachine;
  expect(machine.name, captures.texts.single);
  debugDefaultTargetPlatformOverride = _computerPlatform;
  await pumpApp(
    world.tester,
    size: desktopSize,
    route: const SectionRoute(AppSection.tasks),
    dependencies: buildPairedMachineDependencies(machine),
  );
}

Future<void> _checkTasksAndApprovalsShown(
  MachineRolesUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(find.byType(TasksScreen), findsOneWidget);
  expect(find.text(_tasksSectionLabel), findsWidgets);
  expect(find.text(_approvalsSectionLabel), findsWidgets);
}

Future<void> _checkOnlyRunnerStatusShown(
  MachineRolesUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(find.byType(RunnerDetailScreen), findsOneWidget);
  expect(find.text(captures.texts.single), findsWidgets);
  expect(find.byType(TasksScreen), findsNothing);
  expect(find.text(_tasksSectionLabel), findsNothing);
  expect(find.text(_approvalsSectionLabel), findsNothing);
}
