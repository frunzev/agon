import 'dart:math';

import 'package:agent_orchestration/features/tasks/approve_request/approval_dialog.dart';
import 'package:agent_orchestration/features/tasks/approve_request/approval_text.dart';
import 'package:agent_orchestration/features/tasks/approve_request/approvals_screen.dart';
import 'package:agent_orchestration/shared/data/app_dependencies.dart';
import 'package:agent_orchestration/shared/data/models/approval.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/workflow.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:agent_orchestration/shared/widgets/lists/list_row_data.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/fakes.dart';
import '../../../support/item_menus.dart';
import '../../../support/random_inputs.dart';
import 'support/approvals_screen_scene.dart';

const List<String> _approvalLabels = <String>[reviewLabel];

typedef _ReviewOutcome = ({AppRoute route, bool isAskedHere});

List<ApprovalRequest> _listPendingPool() => listPending(approvalPool);

AppDependencies _buildWithOnly(ApprovalRequest request) {
  return replaceApprovals(buildGalleryDependencies(), <ApprovalRequest>[
    request,
  ]);
}

String _titleOf(AppDependencies dependencies, ApprovalRequest request) {
  final List<Workflow> workflows = dependencies.workflowRepository
      .listWorkflows();
  return describeApprovalTitle(request.action, workflows);
}

Finder _findRequestTitle(
  AppDependencies dependencies,
  ApprovalRequest request,
) {
  return find.descendant(
    of: find.byType(ApprovalsScreen),
    matching: find.text(_titleOf(dependencies, request)),
  );
}

_ReviewOutcome _readOutcome(ApprovalsScene scene) {
  return (
    route: scene.navigation.currentRoute,
    isAskedHere: find.text(approveDecisionLabel).evaluate().isNotEmpty,
  );
}

Future<_ReviewOutcome> _reviewByClick(
  WidgetTester tester,
  Random random,
  ApprovalRequest request,
) async {
  final AppDependencies dependencies = _buildWithOnly(request);
  final ApprovalsScene scene = await pumpApprovalsScreen(
    tester,
    random: random,
    dependencies: dependencies,
  );
  await tapRowTitled(tester, _titleOf(dependencies, request));
  return _readOutcome(scene);
}

Future<ApprovalsScene> _reviewByMenu(
  WidgetTester tester,
  Random random,
  ApprovalRequest request,
) async {
  final AppDependencies dependencies = _buildWithOnly(request);
  final ApprovalsScene scene = await pumpApprovalsScreen(
    tester,
    random: random,
    dependencies: dependencies,
  );
  await rightClick(tester, _findRequestTitle(dependencies, request));
  expect(readMenuLabels(), _approvalLabels);
  await chooseMenuEntry(tester, reviewLabel);
  return scene;
}

List<ApprovalId> _listPendingIds(ApprovalsScene scene) {
  return <ApprovalId>[
    for (final ApprovalRequest request
        in scene.dependencies.approvalRepository.listPendingApprovals())
      request.id,
  ];
}

void main() {
  testWidgets('test_approvals_screen_build_row_property_every_request_'
      'offers_review', (WidgetTester tester) async {
    final Random random = seededRandom(97801);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final AppDependencies dependencies = replaceApprovals(
        buildGalleryDependencies(),
        pickApprovals(random),
      );
      await pumpApprovalsScreen(
        tester,
        random: random,
        dependencies: dependencies,
      );

      for (final ApprovalRequest request
          in dependencies.approvalRepository.listPendingApprovals()) {
        final ListRowData row = findListedRow(
          tester,
          screen: find.byType(ApprovalsScreen),
          key: ValueKey<ApprovalId>(request.id),
        );
        expect(readActionLabels(row), _approvalLabels);
      }
    }
  });

  testWidgets('test_approvals_screen_build_row_property_review_does_what_a_'
      'click_does', (WidgetTester tester) async {
    final Random random = seededRandom(97802);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final ApprovalRequest request = pickOne(random, _listPendingPool());

      final _ReviewOutcome clicked = await _reviewByClick(
        tester,
        random,
        request,
      );
      final ApprovalsScene scene = await _reviewByMenu(
        tester,
        random,
        request,
      );

      expect(_readOutcome(scene), clicked);
    }
  });

  testWidgets('test_approvals_screen_build_row_property_review_never_decides_'
      'the_request', (WidgetTester tester) async {
    final Random random = seededRandom(97803);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final ApprovalRequest request = pickOne(random, _listPendingPool());

      final ApprovalsScene scene = await _reviewByMenu(
        tester,
        random,
        request,
      );

      expect(_listPendingIds(scene), <ApprovalId>[request.id]);
      expect(tester.takeException(), isNull);
    }
  });
}
