import 'package:agent_orchestration/shared/data/models/device.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/runner.dart';
import 'package:agent_orchestration/shared/data/node_backed/current_workspace_lookup.dart';
import 'package:agent_orchestration/shared/data/repository/device_repository.dart';
import 'package:agent_orchestration/shared/data/repository/people_facing_refusal.dart';
import 'package:agent_orchestration/shared/data/repository/record_not_found.dart';
import 'package:agent_orchestration/shared/data/repository/runner_repository.dart';
import 'package:agent_orchestration/shared/data/repository/workspace_repository.dart';
import 'package:agent_orchestration/shared/data/rules/record_lists.dart';
import 'package:agent_orchestration/shared/data/rules/sandbox_rules.dart';
import 'package:flutter/foundation.dart';

import '../record_changes.dart';

const String _runnerKind = 'runner';
const String _notARunnerProblem = 'this device cannot run tasks';
const List<AgentPlace> _placesInNodeOrder = <AgentPlace>[
  AgentPlace.localProcess,
  AgentPlace.container,
];

final class FakeRunnerRepository extends ChangeNotifier
    implements RunnerRepository {
  FakeRunnerRepository({
    required List<Runner> runners,
    required DeviceRepository deviceRepository,
    required WorkspaceRepository workspaceRepository,
    required List<PlaceOffer>? thisDeviceOffers,
    required String? thisRunnerProblem,
  }) : _runners = List<Runner>.unmodifiable(runners),
       _deviceRepository = deviceRepository,
       _workspaceRepository = workspaceRepository,
       _thisDeviceOffers = _copyOffers(thisDeviceOffers),
       _thisRunnerProblem = thisRunnerProblem {
    _deviceRepository.addListener(notifyListeners);
    _workspaceRepository.addListener(notifyListeners);
  }

  final DeviceRepository _deviceRepository;
  final WorkspaceRepository _workspaceRepository;
  final Map<DeviceId, RunnerLink> linksFoundNow = <DeviceId, RunnerLink>{};
  int linkCheckCount = 0;
  List<Runner> _runners;
  List<PlaceOffer>? _thisDeviceOffers;
  String? _thisRunnerProblem;

  @override
  List<Runner> listRunners() {
    final Set<DeviceId> memberIds = _findCurrentWorkspaceMemberIds();
    return List<Runner>.unmodifiable(<Runner>[
      for (final Runner runner in _runners)
        if (memberIds.contains(runner.deviceId)) runner,
    ]);
  }

  @override
  Runner findRunner(DeviceId deviceId) {
    return findRecord(
      listRunners(),
      matches: (Runner runner) => runner.deviceId == deviceId,
      kind: _runnerKind,
      identifier: deviceId.value,
    );
  }

  @override
  Future<Runner> pauseRunner(DeviceId deviceId) async {
    return _storeRunner(findRunner(deviceId).asPaused());
  }

  @override
  Future<Runner> resumeRunner(DeviceId deviceId) async {
    return _storeRunner(findRunner(deviceId).asAcceptingNewRuns());
  }

  @override
  Future<RunnerLink> checkLink(DeviceId deviceId) async {
    linkCheckCount += 1;
    return linksFoundNow[deviceId] ?? findRunner(deviceId).link;
  }

  @override
  List<PlaceOffer>? findThisDeviceOffers() => _thisDeviceOffers;

  @override
  String? findThisRunnerProblem() => _thisRunnerProblem;

  @override
  Future<void> turnSandboxOn() => _offerPlaces(sandboxOnlyPlaces);

  @override
  Future<void> turnSandboxOff() => _offerPlaces(everyPlace);

  Future<void> _offerPlaces(List<AgentPlace> offers) async {
    final List<PlaceOffer>? previousOffers = _thisDeviceOffers;
    if (previousOffers == null) {
      throw PeopleFacingRefusal(_notARunnerProblem);
    }

    final List<PlaceOffer> chosenOffers = <PlaceOffer>[
      for (final AgentPlace place in _placesInNodeOrder)
        if (offers.contains(place))
          PlaceOffer(
            place: place,
            problem: _findPreviousProblem(previousOffers, place),
          ),
    ];
    _thisDeviceOffers = List<PlaceOffer>.unmodifiable(chosenOffers);
    _thisRunnerProblem = _findBlockingProblem(chosenOffers);
    notifyListeners();
  }

  @override
  Future<void> buildRunnerImage() async {
    final List<PlaceOffer>? offers = _thisDeviceOffers;
    if (offers == null) {
      throw PeopleFacingRefusal(_notARunnerProblem);
    }

    _thisDeviceOffers = List<PlaceOffer>.unmodifiable(<PlaceOffer>[
      for (final PlaceOffer offer in offers)
        PlaceOffer(place: offer.place, problem: null),
    ]);
    _thisRunnerProblem = null;
    notifyListeners();
  }

  void hearFirstReportOf(Runner runner) {
    _runners = List<Runner>.unmodifiable(<Runner>[..._runners, runner]);
    notifyListeners();
  }

  @override
  void dispose() {
    _deviceRepository.removeListener(notifyListeners);
    _workspaceRepository.removeListener(notifyListeners);
    super.dispose();
  }

  Set<DeviceId> _findCurrentWorkspaceMemberIds() {
    final WorkspaceId? workspaceId = findCurrentWorkspaceId(
      _workspaceRepository,
    );
    return <DeviceId>{
      for (final Device device in _deviceRepository.listDevices())
        if (!device.revoked && device.workspaces.contains(workspaceId))
          device.id,
    };
  }

  Runner _storeRunner(Runner runner) {
    _runners = replaceRecord(
      _runners,
      matches: (Runner candidate) => candidate.deviceId == runner.deviceId,
      replacement: runner,
    );
    notifyListeners();
    return runner;
  }
}

String? _findPreviousProblem(
  List<PlaceOffer> previousOffers,
  AgentPlace place,
) {
  for (final PlaceOffer offer in previousOffers) {
    if (offer.place == place) {
      return offer.problem;
    }
  }
  return null;
}

String? _findBlockingProblem(List<PlaceOffer> offers) {
  for (final PlaceOffer offer in offers) {
    if (offer.problem == null) {
      return null;
    }
  }
  return offers.first.problem;
}

List<PlaceOffer>? _copyOffers(List<PlaceOffer>? offers) {
  if (offers == null) {
    return null;
  }
  return List<PlaceOffer>.unmodifiable(offers);
}
