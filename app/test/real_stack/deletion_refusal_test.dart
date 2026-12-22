import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/bridge/codecs/catalog_views.dart' as node;
import 'package:agent_orchestration/bridge/codecs/task_values.dart' as node;
import 'package:agent_orchestration/bridge/codecs/workspace_values.dart'
    as node;
import 'package:agent_orchestration/bridge/commands/task_commands.dart'
    as node;
import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/shell/app_route.dart';
import 'package:agent_orchestration/widgets/app_button.dart';

import 'support/real_stack.dart';
import 'support/stack_catalog.dart';
import 'support/stack_later_tasks.dart';
import 'support/stack_navigation.dart';
import 'support/stack_site_projects.dart';
import 'support/stack_waiting.dart';

const String _taskTitle = 'Tidy the readme';
const String _confirmationTitle = 'Delete $siteProjectName?';
const String _refusalTitle = 'Delete project did not work';
const String _refusalReason =
    'a task in project $siteProjectName is running; cancel its run first';
const String _serverAnswerPrefix = 'the app server answered';

Future<void> _startTaskWithoutRunner(
  WidgetTester tester, {
  required RealStack stack,
  required ProjectId projectId,
}) async {
  final node.Task created = await createTaskForLater(
    tester,
    stack: stack,
    projectId: projectId,
    title: _taskTitle,
  );
  final node.StartTaskCommand start = node.StartTaskCommand(
    taskId: created.id,
  );
  await askNode(tester, () => stack.channel.execute(start));
}

void main() {
  final bool isStackMissing = findRealStackSkipReason() != null;

  testWidgets(
    'test_review_deletion_property_node_refusal_keeps_the_project_page',
    (WidgetTester tester) async {
      final StackWithProject opened = await openStackWithSiteProject(tester);
      final RealStack stack = opened.stack;
      final node.Project project = opened.project;
      await _startTaskWithoutRunner(
        tester,
        stack: stack,
        projectId: project.id,
      );
      await openRailSection(tester, label: 'Projects', pageTitle: 'Projects');
      await tapAndWait(
        tester,
        find.text(siteProjectName),
        expected: findPageTitle(siteProjectName),
      );

      await tapAndWait(
        tester,
        find.widgetWithText(AppButton, 'Delete').first,
        expected: find.text(_confirmationTitle),
      );
      await tapWhenShown(
        tester,
        find.widgetWithText(AppButton, 'Delete project').last,
      );
      await waitUntilShown(tester, find.text(_refusalTitle));

      expect(tester.takeException(), isNull);
      expect(find.text(_refusalReason), findsOneWidget);
      expect(find.textContaining(_serverAnswerPrefix), findsNothing);
      expect(stack.navigation.currentRoute, ProjectRoute(project.id));
      await tapWhenShown(
        tester,
        find.widgetWithText(AppButton, 'Keep project').last,
      );
      await waitUntilGone(tester, find.text(_refusalTitle));
      expect(findPageTitle(siteProjectName), findsOneWidget);
      final List<node.ProjectView> projects = await listHomeProjects(
        tester,
        stack: stack,
      );
      expect(projects.single.project.id, project.id);
      await stack.close(tester);
    },
    skip: isStackMissing,
    timeout: realStackTimeout,
  );
}
