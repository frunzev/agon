import 'dart:math';

import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/data/app_dependencies.dart';
import 'package:agent_orchestration/data/fakes.dart';
import 'package:agent_orchestration/data/models/approval.dart';
import 'package:agent_orchestration/data/models/workflow.dart';
import 'package:agent_orchestration/screens/approvals/approval_dialog.dart';
import 'package:agent_orchestration/screens/approvals/approval_text.dart';
import 'package:agent_orchestration/screens/approvals/approvals_screen.dart';

import '../../support/random_inputs.dart';
import 'support/approvals_screen_scene.dart';

const int _screenIterations = 6;

List<double> _rowTops(
  WidgetTester tester,
  AppDependencies dependencies,
  List<ApprovalRequest> pending,
) {
  final List<Workflow> workflows = dependencies.workflowRepository
      .listWorkflows();
  final List<double> tops = <double>[];
  for (final ApprovalRequest request in pending) {
    final String title = describeApprovalTitle(request.action, workflows);
    tops.add(findTopOf(tester, title));
  }
  return tops;
}

Future<AppDependencies> _pumpWithApprovals(
  WidgetTester tester, {
  required Random random,
  required AppDependencies base,
  required List<ApprovalRequest> approvals,
}) async {
  final AppDependencies dependencies = replaceApprovals(base, approvals);
  await pumpApprovalsScreen(
    tester,
    random: random,
    dependencies: dependencies,
  );
  return dependencies;
}

void main() {
  testWidgets('test_build_questions_property_section_only_with_questions', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(616407);
    for (int i = 0; i < _screenIterations; i += 1) {
      final bool hasQuestion = random.nextBool();
      await _pumpWithApprovals(
        tester,
        random: random,
        base: hasQuestion
            ? buildQuestionDependencies()
            : buildGalleryDependencies(),
        approvals: pickApprovals(random),
      );

      expect(
        find.text(questionsSectionTitle),
        hasQuestion ? findsOneWidget : findsNothing,
      );
    }
  });

  testWidgets('test_build_questions_property_questions_come_first', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(616408);
    for (int i = 0; i < _screenIterations; i += 1) {
      final List<ApprovalRequest> pending = listPending(approvalPool);
      await _pumpWithApprovals(
        tester,
        random: random,
        base: buildQuestionDependencies(),
        approvals: pending,
      );

      final double questionsTop = findTopOf(tester, questionsSectionTitle);
      final double approvalsTop = findTopOf(tester, approvalsSectionTitle);
      expect(approvalsTop, greaterThan(questionsTop));
    }
  });

  testWidgets('test_build_questions_property_answers_never_decide_'
      'approvals', (WidgetTester tester) async {
    final Random random = seededRandom(616409);
    for (int i = 0; i < _screenIterations; i += 1) {
      final List<ApprovalRequest> pending = listPending(pickApprovals(random));
      final AppDependencies dependencies = await _pumpWithApprovals(
        tester,
        random: random,
        base: buildQuestionDependencies(),
        approvals: pending,
      );

      expectNoProblem(tester);
      expect(find.text(approveDecisionLabel), findsNothing);
      expect(
        dependencies.approvalRepository.listPendingApprovals(),
        hasLength(pending.length),
      );
    }
  });

  testWidgets('test_build_approval_list_property_one_row_per_request', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(617001);
    for (int i = 0; i < _screenIterations; i += 1) {
      final List<ApprovalRequest> pending = listPending(pickApprovals(random));
      await _pumpWithApprovals(
        tester,
        random: random,
        base: random.nextBool()
            ? buildQuestionDependencies()
            : buildGalleryDependencies(),
        approvals: pending,
      );

      expect(find.text(reviewLabel), findsNWidgets(pending.length));
    }
  });

  testWidgets('test_build_approval_list_property_rows_keep_the_order', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(617002);
    for (int i = 0; i < _screenIterations; i += 1) {
      final List<ApprovalRequest> pending = listPending(approvalPool);
      pending.shuffle(random);
      final AppDependencies dependencies = await _pumpWithApprovals(
        tester,
        random: random,
        base: buildGalleryDependencies(),
        approvals: pending,
      );

      final List<double> tops = _rowTops(tester, dependencies, pending);

      for (int index = 1; index < tops.length; index += 1) {
        expect(tops[index], greaterThan(tops[index - 1]));
      }
    }
  });

  testWidgets('test_build_approval_list_property_rows_sit_under_their_'
      'title', (WidgetTester tester) async {
    final Random random = seededRandom(617003);
    for (int i = 0; i < _screenIterations; i += 1) {
      final List<ApprovalRequest> pending = listPending(approvalPool);
      final AppDependencies dependencies = await _pumpWithApprovals(
        tester,
        random: random,
        base: buildQuestionDependencies(),
        approvals: pending,
      );

      final double titleTop = findTopOf(tester, approvalsSectionTitle);

      for (final double rowTop in _rowTops(tester, dependencies, pending)) {
        expect(rowTop, greaterThan(titleTop));
      }
    }
  });
}
