import 'dart:math';

import 'package:agent_orchestration/shared/data/models/runner.dart';
import 'package:agent_orchestration/shared/data/models/workspace.dart';
import 'package:agent_orchestration/shared/presentation/runner_text.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../support/random_inputs.dart';
import '../../support/sample_runners.dart';
import '../bridge/support/hostile_texts.dart';

const String _lastSeenMarker = 'zq-last-seen-marker';
final RegExp _busyPattern = RegExp(
  r'^(Online|Paused) · (\d+) of (\d+) slots?',
);

AppServerStatus _statusRetrying(Duration retryInterval) {
  return AppServerStatus(
    address: 'relay.acme.dev',
    state: AppServerState.unreachable,
    lastConnectedAt: null,
    retryInterval: retryInterval,
  );
}

void main() {
  test('test_describe_runner_summary_property_busy_never_exceeds_total', () {
    final Random random = seededRandom(931001);
    for (int i = 0; i < propertyIterations; i += 1) {
      final Runner runner = buildOnlineRunner(randomRunner(random));

      final String summary = describeRunnerSummary(
        runner: runner,
        lastSeen: randomHostileText(random),
      );

      final RegExpMatch match = _busyPattern.firstMatch(summary)!;
      final int busy = int.parse(match.group(2)!);
      final int total = int.parse(match.group(3)!);
      expect(busy, inInclusiveRange(0, total));
      expect(match.group(1), runner.acceptingNewRuns ? 'Online' : 'Paused');
    }
  });

  test('test_describe_runner_summary_property_offline_keeps_last_seen', () {
    final Random random = seededRandom(931002);
    for (int i = 0; i < propertyIterations; i += 1) {
      final String lastSeen = randomHostileText(random);

      final String summary = describeRunnerSummary(
        runner: buildOfflineRunner(randomRunner(random)),
        lastSeen: lastSeen,
      );

      expect(summary, 'Offline · last seen $lastSeen');
    }
  });

  test('test_describe_runner_summary_property_last_seen_only_offline', () {
    final Random random = seededRandom(931003);
    for (int i = 0; i < propertyIterations; i += 1) {
      final Runner runner = randomRunner(random);

      final String summary = describeRunnerSummary(
        runner: runner,
        lastSeen: _lastSeenMarker,
      );

      expect(summary.contains(_lastSeenMarker), !runner.online);
      expect(summary, isNotEmpty);
    }
  });

  test('test_describe_server_retry_property_one_second_is_singular', () {
    final Random random = seededRandom(931008);
    for (int i = 0; i < propertyIterations; i += 1) {
      final int seconds = 1 + random.nextInt(3);

      final String retry = describeServerRetry(
        _statusRetrying(Duration(seconds: seconds)),
      );

      final String unit = seconds == 1 ? 'second' : 'seconds';
      expect(retry, endsWith('trying every $seconds $unit'));
    }
  });
}
