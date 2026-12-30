import 'package:agent_orchestration/features/tasks/run_task/task_run_screen.dart';
import 'package:agent_orchestration/features/tasks/start_task/task_start.dart';
import 'package:agent_orchestration/shared/bridge/codecs/run_values.dart'
    as node;
import 'package:agent_orchestration/shared/bridge/codecs/task_views.dart'
    as node;
import 'package:agent_orchestration/shared/bridge/codecs/workspace_values.dart'
    as node;
import 'package:agent_orchestration/shared/bridge/commands/task_commands.dart'
    as node;
import 'package:agent_orchestration/shared/bridge/node/runner_settings.dart'
    as node;
import 'package:agent_orchestration/shared/widgets/forms/composer_button.dart';
import 'package:flutter_test/flutter_test.dart';

import 'support/real_stack.dart';
import 'support/stack_later_tasks.dart';
import 'support/stack_navigation.dart';
import 'support/stack_node_commands.dart';
import 'support/stack_waiting.dart';
import 'support/task_steps.dart';

const String _savedTitle = 'Rotate the keys';
const String _savedDetails = 'Replace the deploy keys of every server.';
const String _editedTitle = 'Rotate the keys and the tokens';
const String _startedTitle = 'Write the changes file';

void main() {
  final bool isStackMissing = findRealStackSkipReason() != null;

  testWidgets(
    'test_tasks_screen_property_no_tasks_shows_the_empty_state',
    (WidgetTester tester) async {
      final RealStack stack = await RealStack.openWithAccount(tester);

      await waitUntilShown(tester, find.text('No tasks yet'));
      final node.TasksView tasks = await executeOnNode(
        tester,
        stack: stack,
        command: node.ListTasksCommand(workspaceId: stack.homeWorkspaceId),
      );

      expect(findPageTitle('Tasks'), findsOneWidget);
      expect(tasks.tasks, isEmpty);
      await stack.close(tester);
    },
    skip: isStackMissing,
    timeout: realStackTimeout,
  );

  testWidgets(
    'test_saved_task_property_page_follows_the_node_and_starts_it',
    (WidgetTester tester) async {
      final StackWithTask opened = await openStackWithLaterTask(
        tester,
        title: _savedTitle,
        details: _savedDetails,
      );
      final RealStack stack = opened.stack;
      await waitUntilShown(tester, find.text(_savedTitle));
      expect(find.textContaining('To do', findRichText: true), findsOneWidget);
      await openSectionItem(
        tester,
        sectionTitle: 'Tasks',
        itemTitle: _savedTitle,
        pageTitle: _savedTitle,
      );
      expect(find.text(_savedDetails), findsOneWidget);

      await executeOnNode(
        tester,
        stack: stack,
        command: node.UpdateTaskCommand(
          taskId: opened.task.id,
          task: buildAgentTask(
            stack: stack,
            projectId: opened.task.projectId,
            title: _editedTitle,
            details: _savedDetails,
            doer: claudeCodeDoer,
            agentPlace: node.AgentPlace.localProcess,
          ),
        ),
      );
      await waitUntilShown(tester, findPageTitle(_editedTitle));
      expect(find.text(_savedTitle), findsNothing);

      await tapAndWait(
        tester,
        find.text(startTaskLabel),
        expected: find.byType(TaskRunScreen),
      );
      final node.Run started = await askNode(
        tester,
        () => readLatestNodeRun(stack, _editedTitle),
      );
      expect(started.taskId, opened.task.id);
      expect(started.status, node.RunStatus.queued);
      await stack.close(tester);
    },
    skip: isStackMissing,
    timeout: realStackTimeout,
  );

  testWidgets(
    'test_started_task_property_runs_the_agent_on_the_runner',
    (WidgetTester tester) async {
      final RealStack stack = await RealStack.openWithAccount(tester);
      await pairRunnerWithProject(
        tester,
        stack: stack,
        agentAccess: node.AgentAccess.readOnly,
      );

      await startNewTaskNow(
        tester,
        stack: stack,
        title: _startedTitle,
        details: 'Note what changed.',
      );
      await waitUntilRunStatus(
        tester,
        stack: stack,
        title: _startedTitle,
        status: node.RunStatus.done,
      );
      await waitUntilGone(tester, find.byTooltip(stopAgentLabel));
      final node.Run finished = await askNode(
        tester,
        () => readLatestNodeRun(stack, _startedTitle),
      );

      expect(find.byTooltip(stopAgentLabel), findsNothing);
      expect(find.text('Done'), findsOneWidget);
      expect(finished.steps.single.name, agentStepName);
      expect(finished.steps.single.result, agentFinishedReply);
      expect(finished.steps.single.runner, isNotNull);
      expect(finished.worktreeBranch, isNotNull);
      await stack.close(tester);
    },
    skip: isStackMissing,
    timeout: realStackTimeout,
  );
}
