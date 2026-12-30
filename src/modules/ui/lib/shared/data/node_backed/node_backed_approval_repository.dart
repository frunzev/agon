import 'package:agent_orchestration/shared/bridge/codecs/approval_views.dart'
    as node;
import 'package:agent_orchestration/shared/bridge/codecs/change_values.dart'
    as node;
import 'package:agent_orchestration/shared/bridge/commands/approval_commands.dart';
import 'package:agent_orchestration/shared/bridge/node/node_command_channel.dart';
import 'package:agent_orchestration/shared/data/models/approval.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/node_backed.dart';
import 'package:agent_orchestration/shared/data/node_backed/mapping.dart';
import 'package:agent_orchestration/shared/data/repository/approval_repository.dart';
import 'package:agent_orchestration/shared/data/repository/record_not_found.dart';
import 'package:flutter/foundation.dart';

const String _approvalKind = 'approval request';

final class NodeBackedApprovalRepository extends ChangeNotifier
    implements ApprovalRepository, NodeSynchronized {
  NodeBackedApprovalRepository({required NodeCommandChannel channel})
    : _channel = channel;

  final NodeCommandChannel _channel;
  final FetchSequence _fetches = FetchSequence();
  List<ApprovalRequest> _approvals = const <ApprovalRequest>[];

  @override
  List<ApprovalRequest> listApprovals() => _approvals;

  @override
  List<ApprovalRequest> listPendingApprovals() {
    final List<ApprovalRequest> pending = <ApprovalRequest>[
      for (final ApprovalRequest request in _approvals)
        if (request.isPending) request,
    ];
    return List<ApprovalRequest>.unmodifiable(pending);
  }

  ApprovalRequest findApproval(ApprovalId approvalId) {
    return findRecord(
      _approvals,
      matches: (ApprovalRequest request) => request.id == approvalId,
      kind: _approvalKind,
      identifier: approvalId.value,
    );
  }

  @override
  Future<void> load() async {
    final int fetch = _fetches.startFetch();
    final node.ApprovalsView view = await executeNodeCommand(
      _channel,
      const ListApprovalsCommand(),
    );
    if (!_fetches.acceptIfNewest(fetch)) {
      return;
    }

    final List<ApprovalRequest> approvals = <ApprovalRequest>[
      for (final node.ApprovalView approvalView in view.approvals)
        mapApprovalViewFromNode(approvalView),
    ];

    _approvals = List<ApprovalRequest>.unmodifiable(approvals);
    notifyListeners();
  }

  @override
  Future<void> applyChange(node.ChangeTopic topic) async {
    switch (topic) {
      case node.AreaChanged(area: node.ChangeArea.approvals):
      case node.AreaChanged(area: node.ChangeArea.workspaces):
        await load();
      case node.AreaChanged():
      case node.RunChanged():
        return;
    }
  }

  @override
  Future<ApprovalRequest> decideApproval(
    ApprovalRequest shown,
    ApprovalDecision decision,
  ) async {
    try {
      await executeNodeCommand(
        _channel,
        DecideApprovalCommand(
          approvalId: shown.id,
          fingerprint: shown.fingerprint,
          decision: decision,
        ),
      );
    } on Object {
      await runLoggingNodeFailures(load);
      rethrow;
    }

    await load();
    return findApproval(shown.id);
  }
}
