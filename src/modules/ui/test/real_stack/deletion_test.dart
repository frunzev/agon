import 'package:agent_orchestration/shared/bridge/codecs/catalog_views.dart'
    as node;
import 'package:agent_orchestration/shared/bridge/commands/deletion_commands.dart'
    as node;
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:flutter_test/flutter_test.dart';

import 'support/real_stack.dart';
import 'support/stack_later_tasks.dart';
import 'support/stack_navigation.dart';
import 'support/stack_node_commands.dart';
import 'support/stack_second_workspaces.dart';
import 'support/stack_site_projects.dart';
import 'support/stack_waiting.dart';
import 'support/stack_workspace_listings.dart';
import 'support/stack_workspaces.dart';

const String _taskTitle = 'Tidy the readme';
const String _taskDetails = 'Fix the broken links.';
const String _noTasksTitle = 'No tasks yet';
const String _secondWorkspaceName = 'lab';

void main() {
  final bool isStackMissing = findRealStackSkipReason() != null;

  testWidgets(
    'test_deleted_project_property_its_page_and_tasks_vanish',
    (WidgetTester tester) async {
      final StackWithTask opened = await openStackWithLaterTask(
        tester,
        title: _taskTitle,
        details: _taskDetails,
      );
      final RealStack stack = opened.stack;
      await openSectionItem(
        tester,
        sectionTitle: 'Projects',
        itemTitle: siteProjectName,
        pageTitle: siteProjectName,
      );

      await executeOnNode(
        tester,
        stack: stack,
        command: node.DeleteProjectCommand(projectId: opened.task.projectId),
      );

      await waitUntilShown(tester, find.text('No projects yet'));
      await waitUntilGone(tester, findPageTitle(siteProjectName));
      expect(findPageTitle('Projects'), findsOneWidget);
      await openRailSection(tester, label: 'Tasks', pageTitle: 'Tasks');
      await waitUntilShown(tester, find.text(_noTasksTitle));
      expect(find.text(_taskTitle), findsNothing);
      await stack.close(tester);
    },
    skip: isStackMissing,
    timeout: realStackTimeout,
  );

  testWidgets(
    'test_deleted_task_property_its_page_returns_to_the_list',
    (WidgetTester tester) async {
      final StackWithTask opened = await openStackWithLaterTask(
        tester,
        title: _taskTitle,
        details: _taskDetails,
      );
      final RealStack stack = opened.stack;
      await openSectionItem(
        tester,
        sectionTitle: 'Tasks',
        itemTitle: _taskTitle,
        pageTitle: _taskTitle,
      );

      await executeOnNode(
        tester,
        stack: stack,
        command: node.DeleteTaskCommand(taskId: opened.task.id),
      );

      await waitUntilShown(tester, find.text(_noTasksTitle));
      await waitUntilGone(tester, findPageTitle(_taskTitle));
      expect(findPageTitle('Tasks'), findsOneWidget);
      await stack.close(tester);
    },
    skip: isStackMissing,
    timeout: realStackTimeout,
  );

  testWidgets(
    'test_deleted_workspace_property_the_app_returns_to_the_last_one',
    (WidgetTester tester) async {
      final RealStack stack = await openStackWithSecondWorkspace(
        tester,
        workspaceName: _secondWorkspaceName,
      );
      final WorkspaceId secondWorkspaceId = stack
          .dependencies
          .workspaceRepository
          .currentWorkspace()
          .id;

      await executeOnNode(
        tester,
        stack: stack,
        command: node.DeleteWorkspaceCommand(workspaceId: secondWorkspaceId),
      );

      await waitUntilShown(tester, findRailWorkspaceName(homeWorkspaceName));
      final List<node.WorkspaceView> workspaces = await listNodeWorkspaces(
        tester,
        stack: stack,
      );
      expect(findRailWorkspaceName(_secondWorkspaceName), findsNothing);
      expect(workspaces.single.workspace.id, stack.homeWorkspaceId);
      expect(
        stack.dependencies.workspaceRepository.currentWorkspace().id,
        stack.homeWorkspaceId,
      );
      await stack.close(tester);
    },
    skip: isStackMissing,
    timeout: realStackTimeout,
  );
}
