import 'package:agent_orchestration/shared/data/models/approval.dart';
import 'package:flutter_test/flutter_test.dart';

import 'gherkin/feature_model.dart';
import 'gherkin/step_pattern.dart';
import 'main_agent_ui_world.dart';

const List<MainAgentUiStep> skillsDecisionSteps = <MainAgentUiStep>[
  MainAgentUiStep(
    pattern: 'the proposed change is approved',
    handler: _checkApproved,
  ),
  MainAgentUiStep(
    pattern: 'the proposed change is denied',
    handler: _checkDenied,
  ),
];

Future<void> _checkApproved(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async => expectProposalDecided(world, ApprovalDecision.approved);

Future<void> _checkDenied(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async => expectProposalDecided(world, ApprovalDecision.denied);

void expectProposalDecided(MainAgentUiWorld world, ApprovalDecision decision) {
  final ApprovalRequest proposal = world.dependencies.approvalRepository
      .listApprovals()
      .single;
  expect(proposal.decision?.decision, decision);
}
