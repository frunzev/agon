import 'package:agent_orchestration/shared/data/models/agent_login.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/runner.dart';
import 'package:agent_orchestration/shared/data/repository/agent_login_repository.dart';
import 'package:agent_orchestration/shared/data/repository/runner_repository.dart';
import 'package:flutter/foundation.dart';
import 'package:flutter_test/flutter_test.dart';

final class LoginReportingRunners extends Fake
    with ChangeNotifier
    implements RunnerRepository {
  LoginReportingRunners({
    required DeviceId deviceId,
    required AgentLoginRepository logins,
    AgentPlace place = AgentPlace.localProcess,
  }) : _deviceId = deviceId,
       _place = place,
       _logins = logins {
    _logins.addListener(notifyListeners);
  }

  final DeviceId _deviceId;
  final AgentLoginRepository _logins;
  final AgentPlace _place;

  @override
  List<Runner> listRunners() {
    return <Runner>[
      Runner(
        deviceId: _deviceId,
        labels: const <String>[],
        slotsTotal: 1,
        slotsBusy: 0,
        link: RunnerLink.localNetwork,
        online: true,
        acceptingNewRuns: true,
        offers: <AgentPlace>[_place],
        allowedHosts: const <String>[],
        agents: _listAgents(_logins.findStatus()!),
      ),
    ];
  }

  @override
  Runner findRunner(DeviceId deviceId) {
    return listRunners().singleWhere(
      (Runner runner) => runner.deviceId == deviceId,
    );
  }

  @override
  List<PlaceOffer> findThisDeviceOffers() {
    return <PlaceOffer>[PlaceOffer(place: _place, problem: null)];
  }

  List<RunnerAgent> _listAgents(AgentLoginStatus status) {
    if (_place == AgentPlace.container) {
      return status.containerLogins;
    }
    return <RunnerAgent>[
      for (final AgentKind agent in AgentKind.values)
        RunnerAgent(
          agent: agent,
          place: AgentPlace.localProcess,
          state: status.findLocalLogin(agent),
        ),
      ...status.extraLogins,
    ];
  }
}
