import 'dart:math';

import 'package:agent_orchestration/data/app_dependencies.dart';
import 'package:agent_orchestration/data/models/approval.dart';
import 'package:agent_orchestration/shell/app_navigation.dart';
import 'package:agent_orchestration/shell/app_route.dart';
import 'package:agent_orchestration/shell/app_section.dart';
import 'package:agent_orchestration/widgets/app_dialog.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../support/app_harness.dart';
import '../support/approval_lookup.dart';
import '../support/gallery_approval_requests.dart';
import '../support/list_harness.dart';
import '../support/random_inputs.dart';

const String _rowTitle = 'Improve skill changelog-entries';
const Map<ApprovalDecision, String> _decisionButtons =
    <ApprovalDecision, String>{
      ApprovalDecision.approved: 'Approve',
      ApprovalDecision.denied: 'Deny',
    };

Future<AppNavigation> _openApprovals(
  WidgetTester tester,
  AppDependencies dependencies,
) {
  return pumpApp(
    tester,
    size: phoneSize,
    route: _approvalsRoute,
    dependencies: dependencies,
  );
}

const SectionRoute _approvalsRoute = SectionRoute(AppSection.approvals);

void main() {
  testWidgets('test_review_approval_property_skill_change_one_tap_decides', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(10041);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final ApprovalDecision decision = pickOne(
        random,
        ApprovalDecision.values,
      );
      final AppDependencies dependencies = buildDependenciesWithApprovals(
        <ApprovalRequest>[galleryImproveSkillApproval],
      );
      await tester.pumpWidget(const SizedBox.shrink());
      await _openApprovals(tester, dependencies);

      await tester.tap(find.text(_rowTitle));
      await pumpFrames(tester);
      await tester.tap(find.text(_decisionButtons[decision]!));
      await pumpFrames(tester);

      final ApprovalRequest request = dependencies.approvalRepository
          .findApproval(galleryImproveSkillApproval.id);
      expect(request.decision?.decision, decision);
      expect(find.byType(AppDialog), findsNothing);
      expect(find.text(_rowTitle), findsNothing);
    }
  });
}
