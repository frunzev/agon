import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/bridge/codecs/catalog_views.dart' as node;
import 'package:agent_orchestration/widgets/app_button.dart';

import 'support/real_stack.dart';
import 'support/stack_catalog.dart';
import 'support/stack_later_tasks.dart';
import 'support/stack_navigation.dart';
import 'support/stack_second_workspaces.dart';
import 'support/stack_site_projects.dart';
import 'support/stack_waiting.dart';
import 'support/stack_workspace_listings.dart';
import 'support/stack_workspaces.dart';
import 'support/task_steps.dart';

const String _taskTitle = 'Tidy the readme';
const String _secondWorkspaceName = 'lab';

Future<RealStack> _openStackWithLaterTask(WidgetTester tester) async {
  final StackWithProject opened = await openStackWithSiteProject(tester);
  await createTaskForLater(
    tester,
    stack: opened.stack,
    projectId: opened.project.id,
    title: _taskTitle,
  );
  return opened.stack;
}

Future<void> _confirmDeletion(
  WidgetTester tester, {
  required String pageButton,
  required String dialogTitle,
  required String dialogButton,
}) async {
  await tapAndWait(
    tester,
    find.widgetWithText(AppButton, pageButton).first,
    expected: find.text(dialogTitle),
  );
  await tapWhenShown(
    tester,
    find.widgetWithText(AppButton, dialogButton).last,
  );
  await waitUntilGone(tester, find.text(dialogTitle));
}

void main() {
  final bool isStackMissing = findRealStackSkipReason() != null;

  testWidgets(
    'test_delete_project_property_dialog_removes_it_and_its_tasks',
    (WidgetTester tester) async {
      final RealStack stack = await _openStackWithLaterTask(tester);
      await openRailSection(tester, label: 'Projects', pageTitle: 'Projects');
      await tapAndWait(
        tester,
        find.text(siteProjectName),
        expected: findPageTitle(siteProjectName),
      );

      await _confirmDeletion(
        tester,
        pageButton: 'Delete',
        dialogTitle: 'Delete $siteProjectName?',
        dialogButton: 'Delete project',
      );

      await waitUntilShown(tester, findPageTitle('Projects'));
      await waitUntilGone(tester, find.text(siteProjectName));
      final List<node.ProjectView> projects = await listHomeProjects(
        tester,
        stack: stack,
      );
      expect(projects, isEmpty);
      expect(
        await askNode(tester, () => findNodeTask(stack, _taskTitle)),
        null,
      );
      await stack.close(tester);
    },
    skip: isStackMissing,
    timeout: realStackTimeout,
  );

  testWidgets(
    'test_delete_task_property_edit_page_removes_it_on_the_node',
    (WidgetTester tester) async {
      final RealStack stack = await _openStackWithLaterTask(tester);
      await openRailSection(tester, label: 'Tasks', pageTitle: 'Tasks');
      await tapAndWait(
        tester,
        find.text(_taskTitle),
        expected: findPageTitle('Edit task'),
      );

      await _confirmDeletion(
        tester,
        pageButton: 'Delete',
        dialogTitle: 'Delete "$_taskTitle"?',
        dialogButton: 'Delete task',
      );

      await waitUntilShown(tester, find.text('No tasks yet'));
      expect(
        await askNode(tester, () => findNodeTask(stack, _taskTitle)),
        null,
      );
      await stack.close(tester);
    },
    skip: isStackMissing,
    timeout: realStackTimeout,
  );

  testWidgets(
    'test_delete_workspace_property_switches_back_and_keeps_the_last',
    (WidgetTester tester) async {
      final RealStack stack = await openStackWithSecondWorkspace(
        tester,
        workspaceName: _secondWorkspaceName,
      );
      await openRailSection(tester, label: 'Settings', pageTitle: 'Settings');

      await _confirmDeletion(
        tester,
        pageButton: 'Delete workspace',
        dialogTitle: 'Delete $_secondWorkspaceName?',
        dialogButton: 'Delete workspace',
      );

      await waitUntilShown(tester, findPageTitle('Projects'));
      await waitUntilShown(tester, findRailWorkspaceName(homeWorkspaceName));
      final List<node.WorkspaceView> workspaces = await listNodeWorkspaces(
        tester,
        stack: stack,
      );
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
