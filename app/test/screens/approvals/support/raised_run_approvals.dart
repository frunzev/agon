import 'dart:math';

import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/data/models/identifiers.dart';

import '../../../support/arriving_approval_repository.dart';
import 'run_prompts_scene.dart';

const Duration _dialogArrivalTime = Duration(seconds: 1);

Future<ArrivingApprovalRepository> pumpRunPromptsAfterRaising(
  WidgetTester tester, {
  required Random random,
  required RunId runId,
  required int number,
}) async {
  final ArrivingApprovalRepository approvals = ArrivingApprovalRepository();
  approvals.raiseApproval(
    buildRunApproval(runId: runId, number: number, random: random),
  );
  await pumpRunPrompts(tester, random: random, approvalRepository: approvals);
  return approvals;
}

Future<void> raisePromptedRunApproval(
  WidgetTester tester, {
  required ArrivingApprovalRepository approvals,
  required Random random,
  required int number,
}) async {
  approvals.raiseApproval(
    buildRunApproval(runId: promptedRunId, number: number, random: random),
  );
  await tester.pump();
  await tester.pump(_dialogArrivalTime);
}
