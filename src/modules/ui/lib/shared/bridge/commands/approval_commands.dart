import 'package:agent_orchestration/shared/bridge/codecs/approval_values.dart';
import 'package:agent_orchestration/shared/bridge/codecs/approval_views.dart';
import 'package:agent_orchestration/shared/bridge/codecs/json_values.dart';
import 'package:agent_orchestration/shared/bridge/commands/node_command.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';

final class ListApprovalsCommand implements NodeCommand<ApprovalsView> {
  const ListApprovalsCommand();

  @override
  String get name => 'list_approvals';

  @override
  JsonObject get arguments => noArguments;

  @override
  ApprovalsView decodeReply(Object? okValue) {
    return ApprovalsView.fromJson(okValue);
  }
}

final class DecideApprovalCommand implements NodeCommand<void> {
  const DecideApprovalCommand({
    required this.approvalId,
    required this.fingerprint,
    required this.decision,
  });

  final ApprovalId approvalId;
  final String fingerprint;
  final ApprovalDecision decision;

  @override
  String get name => 'decide_approval';

  @override
  JsonObject get arguments {
    return <String, Object?>{
      'approval_id': approvalId.value,
      'fingerprint': fingerprint,
      'decision': decision.wireName,
    };
  }

  @override
  void decodeReply(Object? okValue) => decodeNothing(okValue);
}
