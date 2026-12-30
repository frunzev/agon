import 'package:agent_orchestration/shared/bridge/codecs/account_values.dart';
import 'package:agent_orchestration/shared/bridge/codecs/approval_values.dart';
import 'package:agent_orchestration/shared/bridge/codecs/device_values.dart';
import 'package:agent_orchestration/shared/bridge/codecs/json_values.dart';
import 'package:agent_orchestration/shared/bridge/codecs/workspace_values.dart';
import 'package:agent_orchestration/shared/bridge/commands/node_command.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';

final class CreateAccountCommand implements NodeCommand<AccountSummary> {
  const CreateAccountCommand({
    required this.serverAddress,
    required this.setupCode,
    required this.deviceName,
    required this.role,
    required this.workspaceName,
  });

  final String serverAddress;
  final String setupCode;
  final String deviceName;
  final DeviceRole role;
  final String workspaceName;

  @override
  String get name => 'create_account';

  @override
  JsonObject get arguments {
    return <String, Object?>{
      'server_address': serverAddress,
      'setup_code': setupCode,
      'device_name': deviceName,
      'role': role.wireName,
      'workspace_name': workspaceName,
    };
  }

  @override
  AccountSummary decodeReply(Object? okValue) {
    return AccountSummary.fromJson(okValue);
  }
}

final class CreateApprovalCommand implements NodeCommand<ApprovalRequest> {
  const CreateApprovalCommand({required this.runId, required this.action});

  final RunId? runId;
  final ApprovalAction action;

  @override
  String get name => 'create_approval';

  @override
  JsonObject get arguments {
    return <String, Object?>{
      'run_id': runId?.value,
      'action': action.toJson(),
    };
  }

  @override
  ApprovalRequest decodeReply(Object? okValue) {
    return ApprovalRequest.fromJson(okValue);
  }
}

final class ListRepositoriesCommand implements NodeCommand<List<Repository>> {
  const ListRepositoriesCommand({required this.projectId});

  final ProjectId projectId;

  @override
  String get name => 'list_repositories';

  @override
  JsonObject get arguments {
    return <String, Object?>{'project_id': projectId.value};
  }

  @override
  List<Repository> decodeReply(Object? okValue) {
    return decodeList(okValue, Repository.fromJson);
  }
}

final class AgentsMarkdownView implements JsonEncodable {
  const AgentsMarkdownView({required this.markdown});

  factory AgentsMarkdownView.fromJson(Object? json) {
    final JsonObject fields = decodeObject(json);
    return AgentsMarkdownView(
      markdown: readField(fields, 'markdown', decodeText),
    );
  }

  final String markdown;

  @override
  JsonObject toJson() => <String, Object?>{'markdown': markdown};
}

final class ShowAgentsMarkdownCommand
    implements NodeCommand<AgentsMarkdownView> {
  const ShowAgentsMarkdownCommand({
    required this.workspaceId,
    required this.projectId,
  });

  final WorkspaceId workspaceId;
  final ProjectId projectId;

  @override
  String get name => 'show_agents_markdown';

  @override
  JsonObject get arguments {
    return <String, Object?>{
      'workspace_id': workspaceId.value,
      'project_id': projectId.value,
    };
  }

  @override
  AgentsMarkdownView decodeReply(Object? okValue) {
    return AgentsMarkdownView.fromJson(okValue);
  }
}
