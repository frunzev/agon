import 'package:agent_orchestration/shared/data/app_dependencies.dart';
import 'package:agent_orchestration/shared/data/models/device.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/widgets/fact_list.dart';
import 'package:flutter_test/flutter_test.dart';

import '../support/app_harness.dart';
import '../support/fakes.dart';
import '../support/gallery/gallery_identifiers.dart';
import '../support/record_changes.dart';
import 'gherkin/feature_model.dart';
import 'gherkin/scenario_running.dart';
import 'gherkin/step_pattern.dart';
import 'machine_roles_ui_world.dart';
import 'page_ui_steps.dart';

const List<StepDefinition<MachineRolesUiWorld>> revokedDeviceSteps =
    <StepDefinition<MachineRolesUiWorld>>[
      StepDefinition<MachineRolesUiWorld>(
        pattern: '{string} let in {string}',
        handler: _letIn,
      ),
      StepDefinition<MachineRolesUiWorld>(
        pattern: 'only {string} and {string} open one of the workspaces',
        handler: _leaveOneWorkspaceToBoth,
      ),
      StepDefinition<MachineRolesUiWorld>(
        pattern: 'the page warns {string}',
        handler: _checkWarning,
      ),
      StepDefinition<MachineRolesUiWorld>(
        pattern: 'the page does not warn {string}',
        handler: _checkNoWarning,
      ),
      StepDefinition<MachineRolesUiWorld>(
        pattern: 'the page says {string} beside {string}',
        handler: _checkFact,
      ),
    ];

Future<void> _letIn(
  MachineRolesUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final [String approverName, String deviceName] = captures.texts;
  letDeviceIn(world, approverName: approverName, deviceName: deviceName);
}

Future<void> _leaveOneWorkspaceToBoth(
  MachineRolesUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final AppDependencies dependencies = world.app.dependencies;
  final List<Device> devices = dependencies.deviceRepository.listDevices();
  const List<WorkspaceId> theirs = <WorkspaceId>[GalleryWorkspaceIds.personal];
  const List<WorkspaceId> others = <WorkspaceId>[GalleryWorkspaceIds.acme];
  _replaceDevices(world, <Device>[
    for (final Device device in devices)
      if (captures.texts.contains(device.name))
        device.withRole(DeviceRole.client).withWorkspaces(theirs)
      else
        device.withWorkspaces(others),
  ]);
}

Future<void> _checkWarning(
  MachineRolesUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(find.textContaining(captures.texts.single), findsOneWidget);
}

Future<void> _checkNoWarning(
  MachineRolesUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(find.textContaining(captures.texts.single), findsNothing);
}

Future<void> _checkFact(
  MachineRolesUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final [String shown, String term] = captures.texts;
  final FactList factList = world.tester.widget(find.byType(FactList));
  final Fact fact = factList.facts.singleWhere(
    (Fact candidate) => candidate.term == term,
  );
  expect(fact.description.single.text, shown);
}

void letDeviceIn(
  MachineRolesUiWorld world, {
  required String approverName,
  required String deviceName,
}) {
  final AppDependencies dependencies = world.app.dependencies;
  final Device approver = findNamedDevice(dependencies, approverName);
  _replaceDevices(world, <Device>[
    ...dependencies.deviceRepository.listDevices(),
    approver.asLetInBy(
      approver.id,
      id: DeviceId('let-in-$deviceName'),
      name: deviceName,
    ),
  ]);
}

void _replaceDevices(MachineRolesUiWorld world, List<Device> devices) {
  final AppDependencies dependencies = world.app.dependencies;
  world.app.replaceDependencies(
    replaceRepositories(
      dependencies,
      deviceRepository: FakeDeviceRepository(
        devices: devices,
        currentDeviceId: dependencies.deviceRepository.currentDevice().id,
        peerAddressProblem: null,
        gitlessFolderPaths: const <String>{},
      ),
    ),
  );
}
