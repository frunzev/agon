import 'dart:math';

import 'package:agent_orchestration/features/tasks/approve_request/approval_dialog.dart';
import 'package:agent_orchestration/features/tasks/approve_request/approval_text.dart';
import 'package:agent_orchestration/shared/data/app_dependencies.dart';
import 'package:agent_orchestration/shared/data/models/approval.dart';
import 'package:agent_orchestration/shared/data/models/workflow.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:agent_orchestration/shared/parts/action_refusal.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/app_harness.dart';
import '../../../support/approval_lookup.dart';
import '../../../support/fakes.dart';
import '../../../support/gallery/gallery_approvals.dart';
import '../../../support/gallery/gallery_identifiers.dart';
import '../../../support/gallery/gallery_moments.dart';
import '../../../support/gallery_approval_requests.dart';
import '../../../support/random_inputs.dart';
import '../../../support/screens/refused_action_properties.dart';
import 'support/approvals_screen_scene.dart';
import 'support/random_approval_requests.dart';

const int _screenIterations = 6;
const Offset _barrierPoint = Offset(4, 4);

final List<ApprovalRequest> _reviewedHere = <ApprovalRequest>[
  galleryImproveSkillApproval,
  deployApproval,
];

final List<ApprovalRequest> _openedInChat = <ApprovalRequest>[
  galleryApprovals.first,
  galleryRunCommandApproval,
  deleteApproval,
];

String _titleOf(AppDependencies dependencies, ApprovalRequest request) {
  final List<Workflow> workflows = dependencies.workflowRepository
      .listWorkflows();
  return describeApprovalTitle(request.action, workflows);
}

Future<ApprovalsScene> _openRow(
  WidgetTester tester,
  Random random,
  ApprovalRequest request,
) async {
  final AppDependencies dependencies = replaceApprovals(
    buildGalleryDependencies(),
    <ApprovalRequest>[request],
  );
  final ApprovalsScene scene = await pumpApprovalsScreen(
    tester,
    random: random,
    dependencies: dependencies,
  );
  await tapRowTitled(tester, _titleOf(dependencies, request));
  return scene;
}

List<ApprovalRequest> _pendingIn(ApprovalsScene scene) {
  return scene.dependencies.approvalRepository.listPendingApprovals();
}

Future<void> _checkOpensNoPage(
  WidgetTester tester,
  Random random,
  ApprovalRequest request,
) async {
  final ApprovalsScene scene = await _openRow(tester, random, request);

  expectNoProblem(tester);
  expect(scene.navigation.currentRoute, approvalsRoute);
  expect(find.byType(ActionRefusalDialog), findsOneWidget);
  expect(find.textContaining('another workspace'), findsOneWidget);
  expect(_pendingIn(scene).single.id, request.id);
}

void main() {
  testWidgets('test_open_request_property_sign_requests_open_the_change', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(616601);
    for (int i = 0; i < _screenIterations; i += 1) {
      final ApprovalRequest request = galleryApprovals[1];
      final SignWorkflowAction action = request.action as SignWorkflowAction;

      final ApprovalsScene scene = await _openRow(tester, random, request);

      expect(
        scene.navigation.currentRoute,
        WorkflowChangeRoute(action.workflowId),
      );
    }
  });

  testWidgets('test_open_request_property_run_requests_open_the_chat', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(616602);
    for (int i = 0; i < _screenIterations; i += 1) {
      final ApprovalRequest request = pickOne(random, _openedInChat);

      final ApprovalsScene scene = await _openRow(tester, random, request);

      expectNoProblem(tester);
      expect(scene.navigation.currentRoute, TaskRunRoute(request.runId!));
    }
  });

  testWidgets('test_open_run_property_a_task_of_another_workspace_opens_no_'
      'page', (WidgetTester tester) async {
    final Random random = seededRandom(616607);
    for (int i = 0; i < _screenIterations; i += 1) {
      final ApprovalRequest request = withUnknownRun(
        pickOne(random, _openedInChat),
        random,
      );

      await _checkOpensNoPage(tester, random, request);
    }
  });

  testWidgets('test_open_change_property_a_workflow_of_another_workspace_'
      'opens_no_page', (WidgetTester tester) async {
    final Random random = seededRandom(616608);
    for (int i = 0; i < _screenIterations; i += 1) {
      final ApprovalRequest request = buildPendingApproval(
        action: SignWorkflowAction(
          workflowId: randomUnlistedWorkflowId(random),
        ),
        requestedBy: GalleryDeviceIds.airLaptop,
        requestedAt: galleryNow,
      );

      await _checkOpensNoPage(tester, random, request);
    }
  });

  testWidgets('test_open_request_property_skill_and_runless_ask_here', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(616603);
    for (int i = 0; i < _screenIterations; i += 1) {
      final ApprovalRequest request = pickOne(random, _reviewedHere);

      final ApprovalsScene scene = await _openRow(tester, random, request);

      expectNoProblem(tester);
      expect(scene.navigation.currentRoute, approvalsRoute);
      expect(find.text(approveDecisionLabel), findsOneWidget);
      expect(find.text(denyDecisionLabel), findsOneWidget);
    }
  });

  testWidgets('test_review_here_property_a_decision_settles_the_request', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(616604);
    for (int i = 0; i < _screenIterations; i += 1) {
      final ApprovalRequest request = pickOne(random, _reviewedHere);
      final ApprovalDecision decision = pickOne(
        random,
        ApprovalDecision.values,
      );
      final ApprovalsScene scene = await _openRow(tester, random, request);

      await tapButtonLabelled(tester, describeDecisionLabel(decision));

      expectNoProblem(tester);
      expect(_pendingIn(scene), isEmpty);
      final ApprovalRequest decided = scene.dependencies.approvalRepository
          .findApproval(request.id);
      expect(decided.decision!.decision, decision);
    }
  });

  testWidgets('test_review_here_property_dismissing_keeps_it_waiting', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(616605);
    for (int i = 0; i < _screenIterations; i += 1) {
      final ApprovalRequest request = pickOne(random, _reviewedHere);
      final ApprovalsScene scene = await _openRow(tester, random, request);

      await tester.tapAt(_barrierPoint);
      await pumpFrames(tester);

      expectNoProblem(tester);
      expect(find.text(approveDecisionLabel), findsNothing);
      expect(_pendingIn(scene).single.id, request.id);
    }
  });

  testWidgets('test_review_here_property_names_the_asking_device', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(616606);
    for (int i = 0; i < _screenIterations; i += 1) {
      final ApprovalRequest request = pickOne(random, _reviewedHere);

      final ApprovalsScene scene = await _openRow(tester, random, request);

      final String requester = scene.dependencies.deviceRepository
          .findDevice(request.requestedBy)
          .name;
      expect(find.textContaining('Agent on $requester'), findsOneWidget);
    }
  });
}
