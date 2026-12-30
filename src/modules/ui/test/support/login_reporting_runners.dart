import 'package:agent_orchestration/shared/data/models/agent_kind.dart';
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
  }) : _deviceId = deviceId,
       _logins = logins {
    _logins.addListener(notifyListeners);
  }

  final DeviceId _deviceId;
  final AgentLoginRepository _logins;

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
        offers: const <AgentPlace>[AgentPlace.localProcess],
        allowedHosts: const <String>[],
        agents: <RunnerAgent>[
          for (final AgentKind agent in AgentKind.values)
            RunnerAgent(
              agent: agent,
              place: AgentPlace.localProcess,
              state: _logins.findStatus()!.findLocalLogin(agent),
            ),
          ..._logins.findStatus()!.extraLogins,
        ],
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
    return const <PlaceOffer>[
      PlaceOffer(place: AgentPlace.localProcess, problem: null),
    ];
  }
}
