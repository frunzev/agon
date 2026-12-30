import 'dart:math';

import 'package:agent_orchestration/shared/bridge/commands/attached_file_commands.dart';
import 'package:agent_orchestration/shared/bridge/commands/node_command.dart';
import 'package:agent_orchestration/shared/data/models/attached_file.dart';

import '../../../support/random_inputs.dart';
import 'command_shape.dart';
import 'node_json_primitives.dart';
import 'random_file_json.dart';
import 'random_typed_values.dart';

const List<CommandShape> attachedFileCommandShapes = <CommandShape>[
  CommandShape(
    commandName: 'attach_file',
    argumentFields: <String>{'workspace_id', 'path'},
    buildCommand: _buildAttachFile,
    buildReplyJson: _randomAttachedFileJson,
    encodeReply: _encodeAttachedFile,
  ),
  CommandShape(
    commandName: 'read_attached_picture',
    argumentFields: <String>{'workspace_id', 'file_id'},
    buildCommand: _buildReadAttachedPicture,
    buildReplyJson: randomFilePreviewJson,
    encodeReply: encodeValueReply,
  ),
];

NodeCommand<Object?> _buildAttachFile(Random random) {
  return AttachFileCommand(
    workspaceId: randomWorkspaceId(random),
    path: randomText(random),
  );
}

NodeCommand<Object?> _buildReadAttachedPicture(Random random) {
  return ReadAttachedPictureCommand(
    workspaceId: randomWorkspaceId(random),
    fileId: randomUuidText(random),
  );
}

Object? _randomAttachedFileJson(Random random) {
  return <String, Object?>{
    'id': randomUuidText(random),
    'name': randomText(random),
  };
}

Object? _encodeAttachedFile(Object? reply) {
  final AttachedFile file = reply! as AttachedFile;
  return <String, Object?>{'id': file.id, 'name': file.name};
}
