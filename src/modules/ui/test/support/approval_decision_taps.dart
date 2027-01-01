import 'package:agent_orchestration/shared/chat/decision_card.dart';
import 'package:agent_orchestration/shared/data/app_dependencies.dart';
import 'package:agent_orchestration/shared/data/models/approval.dart';
import 'package:flutter_test/flutter_test.dart';

import 'app_harness.dart';
import 'approval_lookup.dart';
import 'gallery/gallery_identifiers.dart';

const Map<ApprovalDecision, String> _decisionButtons =
    <ApprovalDecision, String>{
      ApprovalDecision.approved: 'Approve push',
      ApprovalDecision.denied: 'Deny',
    };

Future<void> tapApprovalDecision(
  WidgetTester tester,
  ApprovalDecision decision,
) async {
  final Finder button = find.text(_decisionButtons[decision]!);
  await tester.ensureVisible(button);
  await pumpFrames(tester);
  await tester.tap(button);
  await pumpFrames(tester);
}

void expectReleasePushDecided(
  AppDependencies dependencies,
  ApprovalDecision decision,
) {
  final ApprovalRequest request = dependencies.approvalRepository.findApproval(
    GalleryApprovalIds.pushRelease,
  );
  expect(request.decision?.decision, decision);
  expect(find.byType(DecisionCard), findsNothing);
}
