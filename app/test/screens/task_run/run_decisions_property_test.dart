import 'dart:math';

import 'package:agent_orchestration/data/app_dependencies.dart';
import 'package:agent_orchestration/data/gallery/gallery_approvals.dart';
import 'package:agent_orchestration/data/gallery/gallery_identifiers.dart';
import 'package:agent_orchestration/data/gallery/gallery_moments.dart';
import 'package:agent_orchestration/data/models/approval.dart';
import 'package:agent_orchestration/data/models/person_step.dart';
import 'package:agent_orchestration/icons/app_icon_kind.dart';
import 'package:agent_orchestration/screens/approvals/approval_dialog.dart';
import 'package:agent_orchestration/screens/task_run/run_decisions.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../support/app_harness.dart';
import '../../support/gallery_approval_requests.dart';
import '../../support/list_harness.dart';
import '../../support/random_inputs.dart';
import '../../support/widget_harness.dart';
import 'support/task_run_screen_scenes.dart';

final List<ApprovalRequest> _requests = <ApprovalRequest>[
  ...galleryApprovals,
  galleryRunCommandApproval,
  galleryImproveSkillApproval,
];

void main() {
  testWidgets('test_build_question_decision_property_each_choice_answers', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(1142051);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final List<String> choices = <String>[
        for (int index = 0; index < random.nextInt(4); index += 1)
          'Choice $index',
      ];
      final List<String> answers = <String>[];
      final OpenPersonStep question = OpenPersonStep(
        runId: shownRunId,
        taskId: GalleryTaskIds.shipRelease24,
        stepName: 'review',
        question: 'Question $i?',
        choices: choices,
        askedAt: galleryNow,
      );
      await pumpScrollableAtWidth(
        tester,
        width: randomWidth(random, least: narrowestWidth, most: widestWidth),
        child: buildQuestionDecision(
          question: question,
          note: 'Note $i',
          onAnswered: answers.add,
        ),
      );

      expect(find.text(question.question), findsOneWidget);
      expect(find.text('Note $i'), findsOneWidget);
      for (final String choice in choices) {
        await tester.tap(find.text(choice));
      }
      expect(answers, choices);
      expect(tester.takeException(), isNull);
    }
  });

  testWidgets('test_build_approval_decision_property_decides_the_request', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(1142052);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final ApprovalRequest request = pickOne(random, _requests);
      final bool isApproved = random.nextBool();
      final AppDependencies dependencies = buildDependenciesWithApprovals(
        <ApprovalRequest>[request],
      );
      await tester.pumpWidget(const SizedBox.shrink());
      await pumpScrollableAtWidth(
        tester,
        width: randomWidth(random, least: narrowestWidth, most: widestWidth),
        child: Builder(
          builder: (BuildContext context) => buildApprovalDecision(
            context: context,
            request: request,
            dependencies: dependencies,
          ),
        ),
      );

      final String label = isApproved
          ? describeApproveLabel(request.action)
          : denyDecisionLabel;
      await tester.tap(find.text(label));
      await pumpFrames(tester);

      final List<ApprovalRequest> pending = dependencies.approvalRepository
          .listApprovals()
          .where((ApprovalRequest listed) => listed.isPending)
          .toList();
      expect(pending, isEmpty);
      expect(tester.takeException(), isNull);
    }
  });

  test('test_choose_approval_icon_property_commands_show_a_terminal', () {
    for (final ApprovalRequest request in _requests) {
      final ApprovalAction action = request.action;
      expect(
        chooseApprovalIcon(action) == AppIconKind.terminal,
        action is RunCommandAction,
      );
    }
  });
}
