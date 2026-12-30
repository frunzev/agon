import 'package:agent_orchestration/features/tasks/approve_request/approval_dialog.dart';
import 'package:agent_orchestration/features/tasks/approve_request/approval_text.dart';
import 'package:agent_orchestration/shared/data/clock.dart';
import 'package:agent_orchestration/shared/data/models/approval.dart';
import 'package:agent_orchestration/shared/data/models/workflow.dart';
import 'package:agent_orchestration/shared/data/repository/approval_repository.dart';
import 'package:agent_orchestration/shared/data/repository/device_repository.dart';
import 'package:agent_orchestration/shared/data/repository/workflow_repository.dart';
import 'package:agent_orchestration/shared/parts/action_refusal.dart';
import 'package:agent_orchestration/shared/presentation/device_names.dart';
import 'package:agent_orchestration/shared/presentation/run_text.dart';
import 'package:agent_orchestration/shared/presentation/time_phrases.dart';
import 'package:agent_orchestration/shared/widgets/app_dialog.dart';
import 'package:flutter/widgets.dart';

final class ApprovalReview {
  const ApprovalReview({
    required this.approvalRepository,
    required this.workflowRepository,
    required this.deviceRepository,
    required this.clock,
  });

  final ApprovalRepository approvalRepository;
  final WorkflowRepository workflowRepository;
  final DeviceRepository deviceRepository;
  final Clock clock;

  Future<void> review({
    required BuildContext context,
    required ApprovalRequest request,
    required String? runLabel,
  }) async {
    final BuildContext rootContext = Navigator.of(
      context,
      rootNavigator: true,
    ).context;
    final ApprovalDecision? decision = await askForDecision(
      context: context,
      request: request,
      runLabel: runLabel,
    );
    if (decision == null || !rootContext.mounted) {
      return;
    }

    await decide(
      rootContext: rootContext,
      request: request,
      decision: decision,
    );
  }

  Future<void> decide({
    required BuildContext rootContext,
    required ApprovalRequest request,
    required ApprovalDecision decision,
  }) {
    final List<Workflow> workflows = workflowRepository.listWorkflows();

    return runShowingRefusal(
      context: rootContext,
      title: describeApprovalTitle(request.action, workflows),
      actionLabel: describeDecisionLabel(decision),
      action: () => approvalRepository.decideApproval(request, decision),
    );
  }

  Future<ApprovalDecision?> askForDecision({
    required BuildContext context,
    required ApprovalRequest request,
    required String? runLabel,
  }) {
    final DeviceNames deviceNames = DeviceNames(
      deviceRepository.listDevices(),
    );
    final String requesterName = deviceNames.describeDevice(
      request.requestedBy,
    );
    final String askedAt = lowercaseFirstLetter(
      describeTimeSince(request.requestedAt, clock.now()),
    );

    return showAppDialog<ApprovalDecision>(
      context: context,
      builder: (BuildContext _) => ApprovalDialog(
        request: request,
        runLabel: runLabel,
        askedBy: 'Agent on $requesterName, $askedAt',
        workflows: workflowRepository.listWorkflows(),
        deviceNames: deviceNames,
      ),
    );
  }
}
