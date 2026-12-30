import 'dart:math';

import 'package:agent_orchestration/shared/bridge/commands/device_commands.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';

import '../support/hostile_texts.dart';
import '../support/random_catalog_json.dart';
import 'support/command_reply_properties.dart';
import 'support/modelled_command_properties.dart';

const int _firstMemberSeed = 6064000;
const int _firstReplySeed = 6065000;

const List<ModelledCommandRow> _commandRows = <ModelledCommandRow>[
  ModelledCommandRow(
    typeName: 'rename_workspace_command',
    commandName: 'rename_workspace',
    build: _buildRenameWorkspace,
  ),
];

const List<ReplyRow> _replyRows = <ReplyRow>[
  ReplyRow(
    typeName: 'rename_workspace_command',
    commandName: 'rename_workspace',
    buildObjectJson: randomWorkspaceJson,
    requiredFields: <String>[
      'id',
      'name',
      'app_server_address',
      'protected_files',
    ],
  ),
];

void main() {
  testModelledCommandRows(_commandRows, _firstMemberSeed);
  testObjectReplyRows(_replyRows, _firstReplySeed);
}

ModelledCommand _buildRenameWorkspace(Random random) {
  final WorkspaceId workspaceId = WorkspaceId(randomHostileText(random));
  final String workspaceName = randomHostileText(random);
  final RenameWorkspaceCommand command = RenameWorkspaceCommand(
    workspaceId: workspaceId,
    workspaceName: workspaceName,
  );
  return (
    command: command,
    givenFields: <Object?>[workspaceId, workspaceName],
    keptFields: <Object?>[command.workspaceId, command.workspaceName],
    expectedArguments: <String, Object?>{
      'workspace_id': workspaceId.value,
      'name': workspaceName,
    },
  );
}
