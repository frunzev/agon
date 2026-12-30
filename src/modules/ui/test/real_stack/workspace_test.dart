import 'package:agent_orchestration/shared/bridge/codecs/catalog_views.dart'
    as node;
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/widgets/app_button.dart';
import 'package:flutter_test/flutter_test.dart';

import '../support/workspace_device_finders.dart';
import 'support/real_stack.dart';
import 'support/stack_navigation.dart';
import 'support/stack_node_reads.dart';
import 'support/stack_pairing.dart';
import 'support/stack_second_workspaces.dart';
import 'support/stack_waiting.dart';
import 'support/stack_workspace_listings.dart';
import 'support/stack_workspaces.dart';

const String _secondWorkspaceName = 'lab';

Future<bool> _isRunnerInWorkspace({
  required RealStack stack,
  required WorkspaceId workspaceId,
}) async {
  final node.DeviceView runner = await fetchNodeDevice(
    stack: stack,
    deviceName: runnerDeviceName,
  );
  return runner.device.workspaces.contains(workspaceId);
}

void main() {
  final bool isStackMissing = findRealStackSkipReason() != null;

  testWidgets(
    'test_workspace_switcher_property_created_workspace_can_be_switched',
    (WidgetTester tester) async {
      final RealStack stack = await openStackWithSecondWorkspace(
        tester,
        workspaceName: _secondWorkspaceName,
      );

      final List<node.WorkspaceView> workspaces = await listNodeWorkspaces(
        tester,
        stack: stack,
      );
      final node.WorkspaceView created = workspaces.singleWhere(
        (node.WorkspaceView view) =>
            view.workspace.name == _secondWorkspaceName,
      );
      final node.WorkspaceView home = workspaces.singleWhere(
        (node.WorkspaceView view) =>
            view.workspace.id == stack.homeWorkspaceId,
      );
      expect(
        created.workspace.appServerAddress,
        home.workspace.appServerAddress,
      );
      expect(
        stack.dependencies.workspaceRepository.currentWorkspace().id,
        created.workspace.id,
      );

      await switchWorkspaceThroughSwitcher(
        tester,
        workspaceName: homeWorkspaceName,
      );
      await waitUntilShown(tester, findRailWorkspaceName(homeWorkspaceName));
      final List<node.WorkspaceView> afterSwitch = await listNodeWorkspaces(
        tester,
        stack: stack,
      );

      expect(findRailWorkspaceName(_secondWorkspaceName), findsNothing);
      expect(
        afterSwitch.map((node.WorkspaceView view) => view.workspace.id),
        unorderedEquals(<WorkspaceId>[
          stack.homeWorkspaceId,
          created.workspace.id,
        ]),
      );
      expect(
        stack.dependencies.workspaceRepository.currentWorkspace().id,
        stack.homeWorkspaceId,
      );
      await stack.close(tester);
    },
    skip: isStackMissing,
    timeout: realStackTimeout,
  );

  testWidgets(
    'test_workspace_settings_property_add_and_remove_change_membership',
    (WidgetTester tester) async {
      final RealStack stack = await RealStack.openWithAccount(tester);
      await startPairedRunner(tester, stack: stack);
      await createWorkspaceAndSwitchToIt(
        tester,
        stack: stack,
        workspaceName: _secondWorkspaceName,
      );
      final WorkspaceId secondWorkspaceId = await askNode(
        tester,
        () => fetchNodeWorkspaceId(
          stack: stack,
          workspaceName: _secondWorkspaceName,
        ),
      );

      await openDevices(tester);
      await waitUntilShown(
        tester,
        findWorkspaceDevice(
          workspaceName: _secondWorkspaceName,
          deviceName: appDeviceName,
        ),
      );
      expect(
        findWorkspaceDevice(
          workspaceName: _secondWorkspaceName,
          deviceName: runnerDeviceName,
        ),
        findsNothing,
      );
      await tapWhenShown(tester, find.text('Add a device'));
      await tapWhenShown(tester, find.widgetWithText(AppButton, 'Add'));
      await waitUntilGone(
        tester,
        find.text('Add a device to $_secondWorkspaceName'),
      );
      await waitUntilShown(
        tester,
        findWorkspaceDevice(
          workspaceName: _secondWorkspaceName,
          deviceName: runnerDeviceName,
        ),
      );
      await waitUntilNodeAgrees(
        tester,
        description: 'the runner in the second workspace',
        check: () =>
            _isRunnerInWorkspace(stack: stack, workspaceId: secondWorkspaceId),
      );

      await tapWhenShown(
        tester,
        findWorkspaceDeviceRemoveButtons(_secondWorkspaceName),
      );
      await waitUntilGone(
        tester,
        findWorkspaceDevice(
          workspaceName: _secondWorkspaceName,
          deviceName: runnerDeviceName,
        ),
      );
      final node.DeviceView removed = await askNode(
        tester,
        () => fetchNodeDevice(stack: stack, deviceName: runnerDeviceName),
      );

      expect(removed.device.workspaces, isNot(contains(secondWorkspaceId)));
      expect(removed.device.workspaces, contains(stack.homeWorkspaceId));
      await stack.close(tester);
    },
    skip: isStackMissing,
    timeout: realStackTimeout,
  );
}
