import 'package:agent_orchestration/shared/bridge/codecs/catalog_views.dart'
    as node;
import 'package:agent_orchestration/shared/bridge/codecs/change_values.dart'
    as node;
import 'package:agent_orchestration/shared/bridge/commands/runner_commands.dart';
import 'package:agent_orchestration/shared/bridge/node/node_command_channel.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/runner.dart';
import 'package:agent_orchestration/shared/data/node_backed.dart';
import 'package:agent_orchestration/shared/data/node_backed/mapping.dart';
import 'package:agent_orchestration/shared/data/repository/record_not_found.dart';
import 'package:agent_orchestration/shared/data/repository/runner_repository.dart';
import 'package:agent_orchestration/shared/data/repository/workspace_repository.dart';
import 'package:flutter/foundation.dart';

const String _runnerKind = 'runner';
const Set<node.ChangeArea> _runnerAreas = <node.ChangeArea>{
  node.ChangeArea.runners,
  node.ChangeArea.devices,
  node.ChangeArea.workspaces,
};

final class NodeBackedRunnerRepository extends ChangeNotifier
    implements RunnerRepository, NodeSynchronized {
  NodeBackedRunnerRepository({
    required NodeCommandChannel channel,
    required WorkspaceRepository workspaceRepository,
  }) : _channel = channel,
       _workspaceRepository = workspaceRepository {
    _workspaceRepository.addListener(_loadAfterWorkspaceChange);
  }

  final NodeCommandChannel _channel;
  final WorkspaceRepository _workspaceRepository;
  final FetchSequence _fetches = FetchSequence();
  List<Runner> _runners = const <Runner>[];
  List<PlaceOffer>? _thisDeviceOffers;
  String? _thisRunnerProblem;

  @override
  List<Runner> listRunners() => _runners;

  @override
  Runner findRunner(DeviceId deviceId) {
    return findRecord(
      _runners,
      matches: (Runner runner) => runner.deviceId == deviceId,
      kind: _runnerKind,
      identifier: deviceId.value,
    );
  }

  @override
  List<PlaceOffer>? findThisDeviceOffers() => _thisDeviceOffers;

  @override
  String? findThisRunnerProblem() => _thisRunnerProblem;

  @override
  Future<void> load() async {
    final int fetch = _fetches.startFetch();
    final node.RunnersView? view = await _fetchRunners();
    if (!_fetches.acceptIfNewest(fetch)) {
      return;
    }

    _runners = _mapRunners(view);
    _thisDeviceOffers = _mapThisDeviceOffers(view);
    _thisRunnerProblem = view?.thisDeviceProblem;
    notifyListeners();
  }

  @override
  Future<void> applyChange(node.ChangeTopic topic) async {
    if (isChangeInAreas(topic, _runnerAreas)) {
      await load();
    }
  }

  @override
  Future<RunnerLink> checkLink(DeviceId deviceId) {
    return executeNodeCommand(_channel, RunnerLinkCommand(deviceId: deviceId));
  }

  @override
  Future<Runner> pauseRunner(DeviceId deviceId) async {
    findRunner(deviceId);
    await executeNodeCommand(_channel, PauseRunnerCommand(deviceId: deviceId));
    await load();
    return findRunner(deviceId);
  }

  @override
  Future<Runner> resumeRunner(DeviceId deviceId) async {
    findRunner(deviceId);
    await executeNodeCommand(
      _channel,
      ResumeRunnerCommand(deviceId: deviceId),
    );
    await load();
    return findRunner(deviceId);
  }

  @override
  Future<void> turnSandboxOn() async {
    await executeNodeCommand(_channel, const TurnSandboxOnCommand());
    await load();
  }

  @override
  Future<void> turnSandboxOff() async {
    await executeNodeCommand(_channel, const TurnSandboxOffCommand());
    await load();
  }

  @override
  Future<void> buildRunnerImage() async {
    await executeNodeCommand(_channel, const BuildRunnerImageCommand());
    await load();
  }

  @override
  void dispose() {
    _workspaceRepository.removeListener(_loadAfterWorkspaceChange);
    super.dispose();
  }

  void _loadAfterWorkspaceChange() {
    startBackgroundNodeWork(load);
  }

  Future<node.RunnersView?> _fetchRunners() async {
    final WorkspaceId? workspaceId = findCurrentWorkspaceId(
      _workspaceRepository,
    );
    if (workspaceId == null) {
      return null;
    }

    return await executeNodeCommand(
      _channel,
      ListRunnersCommand(workspaceId: workspaceId),
    );
  }
}

List<Runner> _mapRunners(node.RunnersView? view) {
  if (view == null) {
    return const <Runner>[];
  }

  final List<Runner> runners = <Runner>[
    for (final node.RunnerView runnerView in view.runners) runnerView.runner,
  ];
  return List<Runner>.unmodifiable(runners);
}

List<PlaceOffer>? _mapThisDeviceOffers(node.RunnersView? view) {
  final List<node.PlaceOffer>? offers = view?.thisDeviceOffers;
  if (offers == null) {
    return null;
  }
  return mapPlaceOffersFromNode(offers);
}
