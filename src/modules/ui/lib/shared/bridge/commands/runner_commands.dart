import 'package:agent_orchestration/shared/bridge/codecs/catalog_views.dart';
import 'package:agent_orchestration/shared/bridge/codecs/json_values.dart';
import 'package:agent_orchestration/shared/bridge/commands/node_command.dart';
import 'package:agent_orchestration/shared/bridge/node/runner_settings.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/runner.dart'
    show RunnerLink;

final class ListRunnersCommand implements NodeCommand<RunnersView> {
  const ListRunnersCommand({required this.workspaceId});

  final WorkspaceId workspaceId;

  @override
  String get name => 'list_runners';

  @override
  JsonObject get arguments {
    return <String, Object?>{'workspace_id': workspaceId.value};
  }

  @override
  RunnersView decodeReply(Object? okValue) => RunnersView.fromJson(okValue);
}

final class RunnerLinkCommand implements NodeCommand<RunnerLink> {
  const RunnerLinkCommand({required this.deviceId});

  final DeviceId deviceId;

  @override
  String get name => 'runner_link';

  @override
  JsonObject get arguments => <String, Object?>{'device_id': deviceId.value};

  @override
  RunnerLink decodeReply(Object? okValue) => RunnerLink.decode(okValue);
}

final class PauseRunnerCommand implements NodeCommand<void> {
  const PauseRunnerCommand({required this.deviceId});

  final DeviceId deviceId;

  @override
  String get name => 'pause_runner';

  @override
  JsonObject get arguments => <String, Object?>{'device_id': deviceId.value};

  @override
  void decodeReply(Object? okValue) => decodeNothing(okValue);
}

final class ChooseAgentOffersCommand implements NodeCommand<void> {
  ChooseAgentOffersCommand({required List<AgentPlace> offers})
    : offers = List<AgentPlace>.unmodifiable(offers);

  final List<AgentPlace> offers;

  @override
  String get name => 'choose_agent_offers';

  @override
  JsonObject get arguments {
    return <String, Object?>{
      'offers': <String>[
        for (final AgentPlace offer in offers) offer.wireName,
      ],
    };
  }

  @override
  void decodeReply(Object? okValue) => decodeNothing(okValue);
}

final class BuildRunnerImageCommand implements NodeCommand<void> {
  const BuildRunnerImageCommand();

  @override
  String get name => 'build_runner_image';

  @override
  JsonObject get arguments => <String, Object?>{};

  @override
  void decodeReply(Object? okValue) => decodeNothing(okValue);
}

final class ResumeRunnerCommand implements NodeCommand<void> {
  const ResumeRunnerCommand({required this.deviceId});

  final DeviceId deviceId;

  @override
  String get name => 'resume_runner';

  @override
  JsonObject get arguments => <String, Object?>{'device_id': deviceId.value};

  @override
  void decodeReply(Object? okValue) => decodeNothing(okValue);
}
