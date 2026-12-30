import 'dart:math';

import 'package:agent_orchestration/shared/bridge/codecs/approval_values.dart';
import 'package:agent_orchestration/shared/bridge/commands/device_commands.dart';
import 'package:agent_orchestration/shared/bridge/commands/node_command.dart';

import '../../../support/random_inputs.dart';
import 'command_shape.dart';
import 'random_catalog_json.dart';
import 'random_typed_values.dart';

const List<CommandShape> workspaceSettingCommandShapes = <CommandShape>[
  CommandShape(
    commandName: 'rename_workspace',
    argumentFields: <String>{'workspace_id', 'name'},
    buildCommand: _buildRenameWorkspace,
    buildReplyJson: randomWorkspaceJson,
    encodeReply: encodeValueReply,
  ),
  CommandShape(
    commandName: 'change_workspace_approval_policy',
    argumentFields: <String>{'workspace_id', 'approval_policy'},
    buildCommand: _buildChangeWorkspaceApprovalPolicy,
    buildReplyJson: randomWorkspaceJson,
    encodeReply: encodeValueReply,
  ),
];

NodeCommand<Object?> _buildRenameWorkspace(Random random) {
  return RenameWorkspaceCommand(
    workspaceId: randomWorkspaceId(random),
    workspaceName: randomText(random),
  );
}

NodeCommand<Object?> _buildChangeWorkspaceApprovalPolicy(Random random) {
  return ChangeWorkspaceApprovalPolicyCommand(
    workspaceId: randomWorkspaceId(random),
    approvalPolicy: pickOne(random, ApprovalPolicy.values),
  );
}
