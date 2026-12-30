import 'dart:typed_data';

import 'package:agent_orchestration/shared/bridge/codecs/repository_file_values.dart'
    as node;
import 'package:agent_orchestration/shared/bridge/commands/attached_file_commands.dart';
import 'package:agent_orchestration/shared/bridge/node/node_command_channel.dart';
import 'package:agent_orchestration/shared/data/models/attached_file.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/repository_files.dart';
import 'package:agent_orchestration/shared/data/node_backed.dart';
import 'package:agent_orchestration/shared/data/node_backed/mapping/repository_file_mapping.dart';
import 'package:agent_orchestration/shared/data/repository/people_facing_refusal.dart';

Future<Uint8List> readAttachedPicture(
  NodeCommandChannel channel, {
  required WorkspaceId workspaceId,
  required AttachedFile file,
}) async {
  final node.FilePreview reply = await executeNodeCommand(
    channel,
    ReadAttachedPictureCommand(workspaceId: workspaceId, fileId: file.id),
  );
  final FilePreview preview = mapFilePreviewFromNode(reply);
  if (preview is! ImageFilePreview) {
    throw PeopleFacingRefusal("${file.name} can't be shown as a picture");
  }
  return preview.bytes;
}
