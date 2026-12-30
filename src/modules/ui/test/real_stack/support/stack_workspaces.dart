import 'package:agent_orchestration/features/main_window/menu/rail_workspace_header.dart';
import 'package:agent_orchestration/features/workspaces/create_workspace/workspace_switcher_dialog.dart';
import 'package:agent_orchestration/shared/bridge/commands/device_commands.dart'
    as node;
import 'package:flutter_test/flutter_test.dart';

import 'real_stack.dart';
import 'stack_node_commands.dart';
import 'stack_waiting.dart';

const String _switcherTitle = 'Switch workspace';

Finder findRailWorkspaceName(String workspaceName) {
  return find.descendant(
    of: find.byType(RailWorkspaceHeader),
    matching: find.text(workspaceName),
  );
}

Finder findSwitcherRow(String workspaceName) {
  return find.descendant(
    of: find.byType(WorkspaceSwitcherDialog),
    matching: find.text(workspaceName),
  );
}

Future<void> openWorkspaceSwitcher(WidgetTester tester) async {
  await tapAndWait(
    tester,
    find.byType(RailWorkspaceHeader),
    expected: find.text(_switcherTitle),
  );
}

Future<void> createWorkspaceAndSwitchToIt(
  WidgetTester tester, {
  required RealStack stack,
  required String workspaceName,
}) async {
  await executeOnNode(
    tester,
    stack: stack,
    command: node.CreateWorkspaceCommand(workspaceName: workspaceName),
  );
  await switchWorkspaceThroughSwitcher(tester, workspaceName: workspaceName);
}

Future<void> switchWorkspaceThroughSwitcher(
  WidgetTester tester, {
  required String workspaceName,
}) async {
  await openWorkspaceSwitcher(tester);
  await tapWhenShown(tester, findSwitcherRow(workspaceName));
  await waitUntilGone(tester, find.byType(WorkspaceSwitcherDialog));
  await waitUntilShown(tester, findRailWorkspaceName(workspaceName));
}
