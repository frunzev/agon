import 'package:agent_orchestration/shared/data/models/runner.dart';
import 'package:agent_orchestration/shared/data/models/workspace.dart';
import 'package:agent_orchestration/shared/data/rules/runner_reach.dart';
import 'package:agent_orchestration/shared/presentation/count_text.dart';
import 'package:agent_orchestration/shared/presentation/device_names.dart';
import 'package:agent_orchestration/shared/presentation/joined_names.dart';
import 'package:agent_orchestration/shared/presentation/time_phrases.dart';

const String serverDownNotice = 'Runners on this network still work.';
const String serverNetworkHint =
    'If its computer is on, check the internet connection of this device.';
const String _neverConnectedText = 'Not connected yet';

int countFreeSlots(List<Runner> runners) {
  int freeSlots = 0;

  for (final Runner runner in runners) {
    final int unusedSlots = runner.slotsTotal - runner.slotsBusy;
    if (runner.online && runner.acceptingNewRuns && unusedSlots > 0) {
      freeSlots += unusedSlots;
    }
  }

  return freeSlots;
}

String describeRunnerFleet(List<Runner> runners) {
  final int onlineCount = runners
      .where((Runner runner) => runner.online)
      .length;
  final String freeSlots = describeCount(
    countFreeSlots(runners),
    singular: 'free slot',
    plural: 'free slots',
  );

  return '$onlineCount of ${runners.length} online · $freeSlots';
}

List<Runner> _listRunnersIn(
  RunnerReach reach, {
  required List<Runner> runners,
  required AppServerStatus server,
}) {
  return <Runner>[
    for (final Runner runner in runners)
      if (findRunnerReach(runner: runner, server: server) == reach) runner,
  ];
}

String describeReachableRunners({
  required List<Runner> runners,
  required AppServerStatus server,
}) {
  final List<Runner> reachableRunners = _listRunnersIn(
    RunnerReach.reachable,
    runners: runners,
    server: server,
  );
  return '${reachableRunners.length} of ${runners.length} reachable';
}

String describeServerOutage({
  required List<Runner> runners,
  required AppServerStatus server,
  required DeviceNames deviceNames,
}) {
  final List<Runner> unreachableRunners = _listRunnersIn(
    RunnerReach.unreachable,
    runners: runners,
    server: server,
  );
  if (unreachableRunners.isEmpty) {
    return serverDownNotice;
  }

  final String waitingNames = joinNames(<String>[
    for (final Runner runner in unreachableRunners)
      deviceNames.describeDevice(runner.deviceId),
  ]);
  return '$serverDownNotice '
      'Runs for $waitingNames wait until the server is back.';
}

String describeRunnerSummary({
  required Runner runner,
  required String lastSeen,
}) {
  if (!runner.online) {
    return 'Offline · last seen $lastSeen';
  }

  final String state = runner.acceptingNewRuns ? 'Online' : 'Paused';
  final String slotNoun = runner.slotsTotal == 1 ? 'slot' : 'slots';
  return '$state · ${runner.slotsBusy} of ${runner.slotsTotal} '
      '$slotNoun busy';
}

String _describeLastConnection(DateTime? lastConnectedAt) {
  if (lastConnectedAt == null) {
    return _neverConnectedText;
  }
  return 'Last connected ${formatClockTime(lastConnectedAt)}';
}

String describeServerRetry(AppServerStatus status) {
  final String lastConnection = _describeLastConnection(
    status.lastConnectedAt,
  );
  final String retryInterval = describeCount(
    status.retryInterval.inSeconds,
    singular: 'second',
    plural: 'seconds',
  );

  return '$lastConnection · trying every $retryInterval';
}
