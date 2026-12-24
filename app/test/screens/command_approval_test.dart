import 'dart:math';

import 'package:agent_orchestration/data/app_dependencies.dart';
import 'package:agent_orchestration/data/gallery/gallery_identifiers.dart';
import 'package:agent_orchestration/data/models/approval.dart';
import 'package:agent_orchestration/shell/app_route.dart';
import 'package:agent_orchestration/screens/chat/decision_card.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../support/app_harness.dart';
import '../support/approval_lookup.dart';
import '../support/gallery_approval_requests.dart';
import '../support/list_harness.dart';
import '../support/random_inputs.dart';

const TaskRunRoute _chatRoute = TaskRunRoute(GalleryRunIds.release42);
const List<String> _toolNames = <String>[
  'Bash',
  'WebFetch',
  'WebSearch',
  'Read',
  'Edit',
];
const Map<ApprovalDecision, String> _decisionButtons =
    <ApprovalDecision, String>{
      ApprovalDecision.approved: 'Approve command',
      ApprovalDecision.denied: 'Deny',
    };

ApprovalRequest _buildCommandApproval(RunCommandAction action) {
  return ApprovalRequest(
    id: galleryRunCommandApproval.id,
    runId: galleryRunCommandApproval.runId,
    action: action,
    requestedBy: galleryRunCommandApproval.requestedBy,
    requestedAt: galleryRunCommandApproval.requestedAt,
    decision: null,
  );
}

void main() {
  testWidgets('test_review_approval_property_command_one_tap_decides', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(10031);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final RunCommandAction action = RunCommandAction(
        tool: pickOne(random, _toolNames),
        summary: 'Fetch ${randomWordPhrase(random)}',
        command: 'https://example.com/${randomWordPhrase(random)}',
      );
      final ApprovalDecision decision = pickOne(
        random,
        ApprovalDecision.values,
      );
      final AppDependencies dependencies = buildDependenciesWithApprovals(
        <ApprovalRequest>[_buildCommandApproval(action)],
      );
      await tester.pumpWidget(const SizedBox.shrink());
      await pumpApp(
        tester,
        size: phoneSize,
        route: _chatRoute,
        dependencies: dependencies,
      );
      await pumpFrames(tester);

      expect(find.text('${action.summary}?'), findsOneWidget);
      expect(find.text(action.command), findsOneWidget);
      await tester.tap(find.text(_decisionButtons[decision]!));
      await pumpFrames(tester);

      final ApprovalRequest request = dependencies.approvalRepository
          .findApproval(galleryRunCommandApproval.id);
      expect(request.decision?.decision, decision);
      expect(find.byType(DecisionCard), findsNothing);
    }
  });
}
