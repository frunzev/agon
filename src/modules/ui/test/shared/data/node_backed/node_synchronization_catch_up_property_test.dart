import 'dart:math';

import 'package:agent_orchestration/shared/bridge/codecs/change_values.dart'
    as node;
import 'package:agent_orchestration/shared/bridge/node/node_command_channel.dart';
import 'package:agent_orchestration/shared/data/node_backed.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';
import '../../bridge/node/support/feed_poll_transport.dart';
import 'support/changing_server.dart';
import 'support/synchronization_rig.dart';

const int _firstSeed = 8613000;
const int _iterations = 20;
const int _timedIterations = 10;
const int _mostSteps = 10;
const int _mostTurnsBetweenSteps = 40;
const int _settlingTurns = 300;
const Duration _shortDelay = Duration(milliseconds: 40);
const Duration _neverEndingDelay = Duration(hours: 1);

enum _ServerStep { tellChanges, forgetChanges, goAway, refuseLoads, handOver }

typedef _CopyRun = ({
  ChangingServer server,
  List<CopiedArea> copies,
  NodeSynchronization synchronization,
});

Future<_CopyRun> _startCopyRun(
  Random random, {
  required Duration retryDelay,
}) async {
  final ChangingServer server = ChangingServer();
  final List<CopiedArea> copies = <CopiedArea>[
    for (final node.ChangeArea area in node.ChangeArea.values)
      CopiedArea(server: server, area: area, random: random),
  ];
  final NodeSynchronization synchronization = NodeSynchronization(
    channel: NodeCommandChannel(
      transport: FeedPollTransport(answer: server.answerPoll),
    ),
    repositoriesInLoadOrder: copies,
    retryDelay: retryDelay,
    recheckAppServer: AppServerRecheckCounter().recheck,
  );

  await synchronization.start();
  return (server: server, copies: copies, synchronization: synchronization);
}

void _changeAreas(Random random, ChangingServer server, {required int count}) {
  for (int i = 0; i < count; i += 1) {
    server.change(pickOne(random, node.ChangeArea.values));
  }
}

Future<void> _changeAreasInSilence(
  Random random,
  ChangingServer server,
) async {
  _changeAreas(random, server, count: 1 + random.nextInt(mostKeptChanges));
  await letFeedTurnsPass(random.nextInt(_mostTurnsBetweenSteps));
}

Future<void> _performStep(
  Random random,
  ChangingServer server,
  _ServerStep step,
) async {
  switch (step) {
    case _ServerStep.tellChanges:
      _changeAreas(random, server, count: random.nextInt(mostKeptChanges));
    case _ServerStep.forgetChanges:
      _changeAreas(
        random,
        server,
        count: mostKeptChanges + 1 + random.nextInt(mostKeptChanges),
      );
    case _ServerStep.goAway:
      server.isAway = true;
      await _changeAreasInSilence(random, server);
      server.isAway = false;
    case _ServerStep.refuseLoads:
      server.isRefusingLoads = true;
      await _changeAreasInSilence(random, server);
      server.isRefusingLoads = false;
    case _ServerStep.handOver:
      await letFeedTurnsPass(_settlingTurns);
      server.handOverToBackupThatMissedOneChange();
      await letFeedTurnsPass(_settlingTurns);
  }
  await letFeedTurnsPass(random.nextInt(_mostTurnsBetweenSteps));
}

Map<node.ChangeArea, int> _countLoads(_CopyRun run) {
  return <node.ChangeArea, int>{
    for (final CopiedArea copy in run.copies) copy.area: copy.loads,
  };
}

void main() {
  test('test_catch_up_property_every_list_ends_like_the_server', () async {
    final Random random = seededRandom(_firstSeed);

    for (int i = 0; i < _iterations; i += 1) {
      final _CopyRun run = await _startCopyRun(
        random,
        retryDelay: Duration.zero,
      );
      final int stepCount = 1 + random.nextInt(_mostSteps);
      for (int step = 0; step < stepCount; step += 1) {
        await _performStep(
          random,
          run.server,
          pickOne(random, _ServerStep.values),
        );
      }
      await letFeedTurnsPass(_settlingTurns);
      await run.synchronization.stop();

      for (final CopiedArea copy in run.copies) {
        expect(copy.version, run.server.readVersion(copy.area));
      }
    }
  });

  test(
    'test_catch_up_property_a_told_change_loads_only_its_own_list',
    () async {
      final Random random = seededRandom(_firstSeed + 1);

      for (int i = 0; i < _iterations; i += 1) {
        final _CopyRun run = await _startCopyRun(
          random,
          retryDelay: Duration.zero,
        );
        final Map<node.ChangeArea, int> expectedLoads = _countLoads(run);
        final int changeCount = random.nextInt(_mostSteps);
        for (int change = 0; change < changeCount; change += 1) {
          final node.ChangeArea area = pickOne(random, node.ChangeArea.values);
          run.server.change(area);
          expectedLoads[area] = expectedLoads[area]! + 1;
          await letFeedTurnsPass(_mostTurnsBetweenSteps);
        }
        await run.synchronization.stop();

        expect(_countLoads(run), expectedLoads);
      }
    },
  );

  test('test_load_everything_later_property_waits_the_retry_delay', () async {
    final Random random = seededRandom(_firstSeed + 2);

    for (int i = 0; i < _iterations; i += 1) {
      final _CopyRun run = await _startCopyRun(
        random,
        retryDelay: _neverEndingDelay,
      );
      final Map<node.ChangeArea, int> expectedLoads = _countLoads(run);
      final node.ChangeArea area = pickOne(random, node.ChangeArea.values);
      run.server.isRefusingLoads = true;
      run.server.change(area);
      expectedLoads[area] = expectedLoads[area]! + 1;
      await letFeedTurnsPass(_settlingTurns);
      await run.synchronization.stop();

      expect(_countLoads(run), expectedLoads);
    }
  });

  test('test_load_everything_later_property_stop_ends_the_retries', () async {
    final Random random = seededRandom(_firstSeed + 3);

    for (int i = 0; i < _timedIterations; i += 1) {
      final _CopyRun run = await _startCopyRun(
        random,
        retryDelay: random.nextBool() ? Duration.zero : _shortDelay,
      );
      run.server.isRefusingLoads = true;
      await _changeAreasInSilence(random, run.server);
      await run.synchronization.stop();
      await letFeedTurnsPass(_settlingTurns);

      final Map<node.ChangeArea, int> loadsAfterStop = _countLoads(run);
      await Future<void>.delayed(_shortDelay * 2);
      expect(_countLoads(run), loadsAfterStop);
    }
  });
}
