import 'package:agent_orchestration/features/workspaces/create_workspace/workspace_settings_screen.dart';
import 'package:agent_orchestration/shared/data/models/approval.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/workspace.dart';
import 'package:agent_orchestration/shared/data/repository/workspace_repository.dart';
import 'package:flutter_test/flutter_test.dart';

import '../features/main_window/settings/support/settings_screen_harness.dart';
import '../support/app_harness.dart';
import '../support/fakes.dart';
import '../support/gallery/gallery_devices.dart';
import '../support/recording_runner_presence.dart';
import 'main_agent_ui_world.dart';

final class SettingsUiWorld implements PageUiWorld {
  SettingsUiWorld({required WidgetTester tester})
    : app = MainAgentUiWorld(tester: tester);

  @override
  final MainAgentUiWorld app;
  late RecordedRunnerPresence presence;

  WidgetTester get tester => app.tester;

  WorkspaceRepository get _workspaces => app.dependencies.workspaceRepository;

  Workspace findWorkspace(String name) {
    return _workspaces.listWorkspaces().singleWhere(
      (Workspace workspace) => workspace.name == name,
    );
  }

  Future<void> saveApprovalPolicy(
    String workspaceName,
    ApprovalPolicy policy,
  ) async {
    await _workspaces.changeApprovalPolicy(
      workspaceId: findWorkspace(workspaceName).id,
      approvalPolicy: policy,
    );
  }

  void useComputer(DeviceId deviceId, RecordedRunnerPresence savedPresence) {
    presence = savedPresence;
    app.replaceDependencies(
      replaceRepositories(
        app.dependencies,
        deviceRepository: FakeDeviceRepository(
          devices: galleryDevices,
          currentDeviceId: deviceId,
          peerAddressProblem: null,
          gitlessFolderPaths: const <String>{},
        ),
        runnerPresence: savedPresence.presence,
      ),
    );
  }

  Future<void> openWorkspaceSettings(String workspaceName) async {
    await _workspaces.switchWorkspace(findWorkspace(workspaceName).id);
    await openTab(SettingsTab.commands);
  }

  Future<void> openTab(SettingsTab tab) async {
    await app.openApp(settingsRoute);
    await selectSettingsTab(tester, tab);
  }
}
