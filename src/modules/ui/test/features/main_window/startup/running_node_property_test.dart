import 'dart:math';

import 'package:agent_orchestration/features/main_window/startup/running_node.dart';
import 'package:agent_orchestration/shared/bridge/node/node_command_failure.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../shared/bridge/node/support/feed_poll_transport.dart';
import '../../../shared/bridge/support/hostile_texts.dart';
import '../../../shared/bridge/support/scripted_node_transport.dart';
import '../../../support/random_inputs.dart';
import 'support/quiet_running_node.dart';

const int _iterations = 10;
const int _largestTurnsBeforeStop = 8;
const int _turnsAfterStop = 12;

Future<RunningNode> _startFollowing(
  Random random,
  QuietRunningNode quietNode,
) async {
  final RunningNode runningNode = quietNode.build();
  await runningNode.synchronization.start();
  await letFeedTurnsPass(random.nextInt(_largestTurnsBeforeStop + 1));
  return runningNode;
}

Future<QuietRunningNode> _followThenStop(Random random) async {
  final QuietRunningNode quietNode = QuietRunningNode(
    stopReply: encodeSuccessReply(null),
  );
  final RunningNode runningNode = await _startFollowing(random, quietNode);

  await runningNode.stop();
  return quietNode;
}

void main() {
  test('test_stop_property_asks_the_node_to_stop_once', () async {
    final Random random = seededRandom(97101);

    for (int i = 0; i < _iterations; i += 1) {
      final QuietRunningNode quietNode = await _followThenStop(random);

      expect(quietNode.transport.stopRequests, 1);
    }
  });

  test('test_stop_property_no_node_change_is_followed_after_it', () async {
    final Random random = seededRandom(97102);

    for (int i = 0; i < _iterations; i += 1) {
      final QuietRunningNode quietNode = await _followThenStop(random);
      final int exchangesAtStop = quietNode.transport.exchanges.length;
      await letFeedTurnsPass(_turnsAfterStop);

      expect(quietNode.transport.exchanges, hasLength(exchangesAtStop));
    }
  });

  test('test_stop_property_raises_the_node_refusal', () async {
    final Random random = seededRandom(97103);

    for (int i = 0; i < _iterations; i += 1) {
      final String message = randomHostileText(random);
      final QuietRunningNode quietNode = QuietRunningNode(
        stopReply: encodeErrorReply(message),
      );
      final RunningNode runningNode = await _startFollowing(random, quietNode);

      await expectLater(
        runningNode.stop(),
        throwsA(
          isA<NodeCommandFailure>().having(
            (NodeCommandFailure failure) => failure.message,
            'message',
            message,
          ),
        ),
      );
      expect(quietNode.transport.stopRequests, 1);
    }
  });
}
