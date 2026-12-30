import 'package:agent_orchestration/shared/bridge/codecs/agent_choice_values.dart';
import 'package:agent_orchestration/shared/bridge/codecs/device_values.dart';
import 'package:agent_orchestration/shared/bridge/codecs/identifier_codecs.dart';
import 'package:agent_orchestration/shared/bridge/codecs/json_values.dart';
import 'package:agent_orchestration/shared/bridge/commands/node_command.dart';
import 'package:agent_orchestration/shared/data/models/agon_action.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';

final class AgonChatView implements JsonEncodable {
  const AgonChatView({
    required this.workspaceId,
    required this.runId,
    required this.firstMessage,
    required this.choice,
    required this.runsOn,
  });

  factory AgonChatView.fromJson(Object? json) {
    final JsonObject fields = decodeObject(json);
    return AgonChatView(
      workspaceId: readField(fields, 'workspace_id', decodeWorkspaceId),
      runId: readField(fields, 'run_id', decodeRunId),
      firstMessage: readField(fields, 'first_message', decodeText),
      choice: readField(fields, 'choice', decodeAgentChoice),
      runsOn: readField(fields, 'runs_on', decodeRunnerTarget),
    );
  }

  final WorkspaceId workspaceId;
  final RunId runId;
  final String firstMessage;
  final AgentChoice choice;
  final RunnerTarget runsOn;

  @override
  JsonObject toJson() {
    return <String, Object?>{
      'workspace_id': workspaceId.value,
      'run_id': runId.value,
      'first_message': firstMessage,
      'choice': encodeAgentChoice(choice),
      'runs_on': encodeRunnerTarget(runsOn),
    };
  }
}

AgonChatView? _decodeFoundChat(Object? okValue) {
  return okValue == null ? null : AgonChatView.fromJson(okValue);
}

final class FindAgonChatCommand implements NodeCommand<AgonChatView?> {
  const FindAgonChatCommand();

  @override
  String get name => 'find_agon_chat';

  @override
  JsonObject get arguments => const <String, Object?>{};

  @override
  AgonChatView? decodeReply(Object? okValue) => _decodeFoundChat(okValue);
}

final class StartAgonChatCommand implements NodeCommand<AgonChatView?> {
  const StartAgonChatCommand({
    required this.workspaceId,
    required this.message,
    this.choice,
    this.runsOn,
  });

  final WorkspaceId workspaceId;
  final String message;
  final AgentChoice? choice;
  final RunnerTarget? runsOn;

  @override
  String get name => 'start_agon_chat';

  @override
  JsonObject get arguments {
    final RunnerTarget? target = runsOn;
    return <String, Object?>{
      'workspace_id': workspaceId.value,
      'message': message,
      ...writeChoiceField(choice),
      if (target != null) 'runs_on': encodeRunnerTarget(target),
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
