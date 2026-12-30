import 'dart:async';

import 'package:agent_orchestration/features/tasks/approve_request/approval_policy_field.dart';
import 'package:agent_orchestration/shared/data/models/approval.dart';
import 'package:agent_orchestration/shared/data/models/workspace.dart';
import 'package:agent_orchestration/shared/data/repository/workspace_repository.dart';
import 'package:agent_orchestration/shared/parts/action_refusal.dart';
import 'package:agent_orchestration/shared/parts/muted_note.dart';
import 'package:agent_orchestration/shared/presentation/approval_policy_text.dart';
import 'package:agent_orchestration/shared/widgets/forms/choice_list_field.dart';
import 'package:agent_orchestration/shared/widgets/page_section.dart';
import 'package:flutter/widgets.dart';

class WorkspaceApprovalPolicySection extends StatelessWidget {
  const WorkspaceApprovalPolicySection({
    required this.workspaceRepository,
    super.key,
  });

  final WorkspaceRepository workspaceRepository;

  @override
  Widget build(BuildContext context) {
    final Workspace workspace = workspaceRepository.currentWorkspace();

    return PageSection(
      title: approvalPolicyLabel,
      children: <Widget>[
        const MutedNote(workspaceApprovalPolicyNote),
        ChoiceListField<ApprovalPolicy>(
          options: buildApprovalPolicyChoices(),
          selected: workspace.approvalPolicy,
          onChanged: (ApprovalPolicy policy) => unawaited(
            _changeApprovalPolicy(
              context,
              workspace: workspace,
              policy: policy,
            ),
          ),
        ),
      ],
    );
  }

  Future<void> _changeApprovalPolicy(
    BuildContext context, {
    required Workspace workspace,
    required ApprovalPolicy policy,
  }) async {
    if (policy == workspace.approvalPolicy) {
      return;
    }

    await runShowingRefusal(
      context: context,
      title: approvalPolicyLabel,
      actionLabel: changeSettingLabel,
      action: () => workspaceRepository.changeApprovalPolicy(
        workspaceId: workspace.id,
        approvalPolicy: policy,
      ),
    );
  }
}
