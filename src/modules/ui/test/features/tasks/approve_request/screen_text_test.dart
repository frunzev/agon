import 'dart:math';

import 'package:agent_orchestration/features/tasks/approve_request/approval_text.dart';
import 'package:agent_orchestration/features/tasks/run_task/tool_step_view.dart';
import 'package:agent_orchestration/shared/data/models/approval.dart';
import 'package:agent_orchestration/shared/data/models/run.dart';
import 'package:agent_orchestration/shared/icons/app_icon_kind.dart';
import 'package:agent_orchestration/shared/widgets/mixed_text.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/gallery/gallery_approvals.dart';
import '../../../support/gallery/gallery_moments.dart';
import '../../../support/gallery/gallery_workflows.dart';
import '../../../support/random_inputs.dart';

String joinSegments(List<TextSegment> segments) {
  return segments.map((TextSegment segment) => segment.text).join();
}

void main() {
  test('test_describe_approval_title_property_names_the_action', () {
    for (final ApprovalRequest request in galleryApprovals) {
      final String title = describeApprovalTitle(
        request.action,
        galleryWorkflows,
      );
      expect(title, isNotEmpty);
    }
    expect(
      describeApprovalTitle(
        const DeployAction(target: 'production'),
        galleryWorkflows,
      ),
      'Deploy to production',
    );
    expect(
      describeApprovalTitle(
        const DeleteBranchOrFilesAction(
          repository: 'github.com/acme/docs',
          what: 'branch main',
        ),
        galleryWorkflows,
      ),
      'Delete branch main in acme/docs',
    );
  });

  test('test_describe_approval_context_property_mentions_run_label', () {
    final Random random = seededRandom(6005);

    for (int i = 0; i < propertyIterations; i += 1) {
      final String label = 'release #${random.nextInt(500)}';
      final String text = joinSegments(
        describeApprovalContext(
          action: PushCommitsAction(
            repository: 'github.com/acme/app',
            branch: 'release',
            commits: const <String>['a'],
          ),
          runLabel: label,
          change: null,
        ),
      );

      expect(text, '$label · acme/app');
    }
    expect(
      joinSegments(
        describeApprovalContext(
          action: galleryApprovals.last.action,
          runLabel: null,
          change: null,
        ),
      ),
      'Not signed yet',
    );
  });

  test('test_describe_waiting_approvals_property_states_the_count', () {
    final Random random = seededRandom(6006);

    for (int i = 0; i < propertyIterations; i += 1) {
      final int count = 1 + random.nextInt(50);
      final String text = describeWaitingApprovals(count);

      expect(text, startsWith('$count waiting.'));
      expect(text, endsWith('needs your approval.'));
    }
  });

  test('test_describe_waiting_approvals_property_rejects_no_requests', () {
    final Random random = seededRandom(6007);

    for (int i = 0; i < propertyIterations; i += 1) {
      final int count = -random.nextInt(50);

      expect(() => describeWaitingApprovals(count), throwsArgumentError);
    }
  });

  test('test_describe_push_request_property_noun_agrees_with_count', () {
    final Random random = seededRandom(6010);

    for (int i = 0; i < propertyIterations; i += 1) {
      final int commitCount = 1 + random.nextInt(50);
      final String? runLabel = random.nextBool() ? 'run #$i' : null;
      final String expectedEnding = commitCount == 1
          ? 'push 1 commit.'
          : 'push $commitCount commits.';

      final String text = describePushRequest(
        runLabel: runLabel,
        commitCount: commitCount,
      );

      expect(
        text,
        startsWith(
          runLabel == null ? 'An agent wants ' : 'The agent in $runLabel ',
        ),
      );
      expect(text, endsWith(expectedEnding));
    }
  });

  test('test_describe_action_request_property_names_the_asking_agent', () {
    final Random random = seededRandom(6011);

    for (int i = 0; i < propertyIterations; i += 1) {
      final String? runLabel = random.nextBool()
          ? '${randomWordPhrase(random)} #$i'
          : null;

      final String text = describeActionRequest(runLabel: runLabel);

      expect(text, endsWith(' asks before it does this.'));
      if (runLabel == null) {
        expect(text, 'An agent asks before it does this.');
      } else {
        expect(text, 'The agent in $runLabel asks before it does this.');
      }
    }
  });

  test('test_choose_log_line_icon_property_errors_always_alert', () {
    final Random random = seededRandom(6008);

    for (int i = 0; i < propertyIterations; i += 1) {
      final bool isError = random.nextBool();
      final String text = pickOne(random, <String>[
        'Ran xcodebuild',
        'Edited a file',
        randomText(random),
      ]);
      final AppIconKind icon = chooseLogLineIcon(
        LogLine(
          at: galleryNow,
          stepName: 'build',
          text: text,
          isError: isError,
          toolActivity: null,
        ),
      );

      if (isError) {
        expect(icon, AppIconKind.alert);
      } else {
        expect(icon == AppIconKind.alert, isFalse);
      }
    }
  });
}
