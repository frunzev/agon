import 'package:agent_orchestration/features/projects/push_changes/kept_branch_text.dart';
import 'package:agent_orchestration/features/tasks/shared/open_files_button.dart';
import 'package:agent_orchestration/shared/bridge/codecs/repository_file_values.dart'
    as node;
import 'package:agent_orchestration/shared/bridge/codecs/run_values.dart'
    as node;
import 'package:flutter_test/flutter_test.dart';

import 'support/branch_picker_finding.dart';
import 'support/real_stack.dart';
import 'support/runner_device.dart';
import 'support/runner_stacks.dart';
import 'support/stack_approvals.dart';
import 'support/stack_files.dart';
import 'support/stack_navigation.dart';
import 'support/stack_waiting.dart';
import 'support/task_steps.dart';

const String _taskTitle = 'Publish the billing rename';
const String _notPushedLine = 'Finished, you denied the push';
const String _agentChangeName = 'CHANGES.md';

Future<bool> _isBranchOffered(RealStack stack, String taskBranch) async {
  final node.AvailableRepositoryBranches? source =
      await findLocalRepositorySource(stack);
  if (source == null) {
    return false;
  }
  return source.taskBranches.contains(taskBranch);
}

void main() {
  final bool isStackMissing = findRealStackSkipReason() != null;

  testWidgets(
    'test_not_pushed_property_a_denied_push_points_at_the_kept_branch',
    (WidgetTester tester) async {
      final (:RealStack stack, :RunnerDevice runner) =
          await openStackAskingBeforePushes(tester);
      await startPublishingTask(tester, stack: stack, title: _taskTitle);
      await denyShownPush(tester, await readWaitingPush(tester, stack));
      await waitUntilRunStatus(
        tester,
        stack: stack,
        title: _taskTitle,
        status: node.RunStatus.done,
      );
      final node.Run finished = await askNode(
        tester,
        () => readLatestNodeRun(stack, _taskTitle),
      );
      final String taskBranch = finished.worktreeBranch ?? '';
      await waitUntilNodeAgrees(
        tester,
        description: 'the runner offering $taskBranch',
        check: () => _isBranchOffered(stack, taskBranch),
      );

      await openRailSection(tester, label: 'Tasks', pageTitle: 'Tasks');
      await waitUntilShown(tester, find.text(_notPushedLine));
      final bool saysDone = find.text('Done').evaluate().isNotEmpty;
      await tapAndWait(
        tester,
        find.text(_taskTitle),
        expected: findPageTitle(_taskTitle),
      );
      await waitUntilShown(tester, find.text(keptBranchesTitle));
      final bool namesTheBranch = find
          .textContaining(taskBranch, findRichText: true)
          .evaluate()
          .isNotEmpty;
      await tapAndWait(
        tester,
        find.byTooltip(openFilesLabel),
        expected: findPageTitle('Files'),
      );
      await waitUntilShown(tester, findBranchPicker(taskBranch));
      await waitUntilShown(tester, find.text(_agentChangeName));
      final List<String> pushed = await askNode(
        tester,
        runner.listPushedTaskBranches,
      );

      expect(taskBranch, startsWith('task/'));
      expect(saysDone, isFalse);
      expect(namesTheBranch, isTrue);
      expect(pushed, isEmpty);
      await stack.close(tester);
    },
    skip: isStackMissing,
    timeout: realStackTimeout,
  );
}
