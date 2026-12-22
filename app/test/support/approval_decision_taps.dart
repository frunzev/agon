import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/data/app_dependencies.dart';
import 'package:agent_orchestration/data/gallery/gallery_identifiers.dart';
import 'package:agent_orchestration/data/models/approval.dart';
import 'package:agent_orchestration/widgets/app_dialog.dart';

import 'app_harness.dart';
import 'approval_lookup.dart';

const Map<ApprovalDecision, String> _decisionButtons =
    <ApprovalDecision, String>{
      ApprovalDecision.approved: 'Approve',
      ApprovalDecision.denied: 'Deny',
    };

Future<void> tapApprovalDecision(
  WidgetTester tester,
  ApprovalDecision decision,
) async {
  await tester.tap(find.text(_decisionButtons[decision]!));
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
  expect(find.byType(AppDialog), findsNothing);
}
