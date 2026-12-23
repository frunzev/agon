import 'package:agent_orchestration/bridge/codecs/identifier_codecs.dart';
import 'package:agent_orchestration/bridge/codecs/json_values.dart';
import 'package:agent_orchestration/bridge/commands/node_command.dart';
import 'package:agent_orchestration/data/models/agon_action.dart';
import 'package:agent_orchestration/data/models/identifiers.dart';

final class AgonChatView implements JsonEncodable {
  const AgonChatView({required this.runId, required this.firstMessage});

  factory AgonChatView.fromJson(Object? json) {
    final JsonObject fields = decodeObject(json);
    return AgonChatView(
      runId: readField(fields, 'run_id', decodeRunId),
      firstMessage: readField(fields, 'first_message', decodeText),
    );
  }

  final RunId runId;
  final String firstMessage;

  @override
  JsonObject toJson() {
    return <String, Object?>{
      'run_id': runId.value,
      'first_message': firstMessage,
    };
  }
}

AgonChatView? _decodeFoundChat(Object? okValue) {
  return okValue == null ? null : AgonChatView.fromJson(okValue);
}

final class FindAgonChatCommand implements NodeCommand<AgonChatView?> {
  const FindAgonChatCommand({required this.workspaceId});

  final WorkspaceId workspaceId;

  @override
  String get name => 'find_agon_chat';

  @override
  JsonObject get arguments {
    return <String, Object?>{'workspace_id': workspaceId.value};
  }

  @override
  AgonChatView? decodeReply(Object? okValue) => _decodeFoundChat(okValue);
}

final class StartAgonChatCommand implements NodeCommand<AgonChatView?> {
  const StartAgonChatCommand({
    required this.workspaceId,
    required this.message,
  });

  final WorkspaceId workspaceId;
  final String message;

  @override
  String get name => 'start_agon_chat';

  @override
  JsonObject get arguments {
    return <String, Object?>{
      'workspace_id': workspaceId.value,
      'message': message,
    };
  }

  @override
  AgonChatView? decodeReply(Object? okValue) => _decodeFoundChat(okValue);
}

final class LookUpForAgonCommand implements NodeCommand<Object?> {
  const LookUpForAgonCommand(this.action);

  final AgonAction action;

  @override
  String get name => action.name;

  @override
  JsonObject get arguments => action.arguments;

  @override
  Object? decodeReply(Object? okValue) => okValue;
}
