import 'package:agent_orchestration/shared/bridge/codecs/catalog_views.dart';
import 'package:agent_orchestration/shared/bridge/codecs/json_values.dart';
import 'package:agent_orchestration/shared/bridge/commands/node_command.dart';
import 'package:agent_orchestration/shared/bridge/node/runner_settings.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/runner.dart'
    show RunnerLink;
import 'package:agent_orchestration/shared/data/rules/sandbox_rules.dart';

const String _chooseAgentOffersName = 'choose_agent_offers';

JsonObject _describeOffers(
  List<AgentPlace> places, {
  required bool acceptsDanger,
}) {
  return <String, Object?>{
    'offers': <String>[for (final AgentPlace place in places) place.wireName],
    'accepts_danger': acceptsDanger,
  };
}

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

final class TurnSandboxOnCommand implements NodeCommand<void> {
  const TurnSandboxOnCommand();

  @override
  String get name => _chooseAgentOffersName;

  @override
  JsonObject get arguments {
    return _describeOffers(sandboxOnlyPlaces, acceptsDanger: false);
  }

  @override
  void decodeReply(Object? okValue) => decodeNothing(okValue);
}

final class TurnSandboxOffCommand implements NodeCommand<void> {
  const TurnSandboxOffCommand();

  @override
  String get name => _chooseAgentOffersName;

  @override
  JsonObject get arguments {
    return _describeOffers(everyPlace, acceptsDanger: true);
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
