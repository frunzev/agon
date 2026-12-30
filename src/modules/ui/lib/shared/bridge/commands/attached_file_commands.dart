import 'package:agent_orchestration/shared/bridge/codecs/json_values.dart';
import 'package:agent_orchestration/shared/bridge/codecs/repository_file_values.dart';
import 'package:agent_orchestration/shared/bridge/commands/node_command.dart';
import 'package:agent_orchestration/shared/data/models/attached_file.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';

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

final class ReadAttachedPictureCommand implements NodeCommand<FilePreview> {
  const ReadAttachedPictureCommand({
    required this.workspaceId,
    required this.fileId,
  });

  final WorkspaceId workspaceId;
  final String fileId;

  @override
  String get name => 'read_attached_picture';

  @override
  JsonObject get arguments {
    return <String, Object?>{
      'workspace_id': workspaceId.value,
      'file_id': fileId,
    };
  }

  @override
  FilePreview decodeReply(Object? okValue) => FilePreview.fromJson(okValue);
}
