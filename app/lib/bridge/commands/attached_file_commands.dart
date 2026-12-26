import 'package:agent_orchestration/bridge/codecs/json_values.dart';
import 'package:agent_orchestration/bridge/commands/node_command.dart';
import 'package:agent_orchestration/data/models/attached_file.dart';
import 'package:agent_orchestration/data/models/identifiers.dart';

final class AttachFileCommand implements NodeCommand<AttachedFile> {
  const AttachFileCommand({required this.workspaceId, required this.path});

  final WorkspaceId workspaceId;
  final String path;

  @override
  String get name => 'attach_file';

  @override
  JsonObject get arguments {
    return <String, Object?>{'workspace_id': workspaceId.value, 'path': path};
  }

  @override
  AttachedFile decodeReply(Object? okValue) => AttachedFile.fromJson(okValue);
}
