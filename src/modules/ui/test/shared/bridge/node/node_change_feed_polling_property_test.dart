import 'dart:async';
import 'dart:convert';
import 'dart:math';

import 'package:agent_orchestration/shared/bridge/codecs/change_values.dart';
import 'package:agent_orchestration/shared/bridge/codecs/json_values.dart';
import 'package:agent_orchestration/shared/bridge/node/node_change_feed.dart';
import 'package:agent_orchestration/shared/bridge/node/node_command_channel.dart';
import 'package:agent_orchestration/shared/bridge/node/node_command_failure.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';
import '../support/node_json_primitives.dart';
import '../support/scripted_node_transport.dart';
import '../support/wire_json_edits.dart';
import 'support/feed_poll_transport.dart';
import 'support/random_poll_script.dart';

const int _firstSeed = 6271000;
const int _modelIterations = 10;
const Duration _feedPatience = Duration(seconds: 10);
const String _doneEvent = 'done';
const String _malformedEvent = 'malformed';
const String _dataField = 'data';
const String _failureField = 'failure';

typedef _FeedModel = ({
  List<Object?> events,
  List<int> pollSequences,
  int recoveries,
});

String _readFailureMessage(String replyJson) {
  final JsonObject reply = decodeObject(jsonDecode(replyJson));
  return reply['error']! as String;
}

_FeedModel _modelFeed(List<PollAnswer> script, int afterSequence) {
  final List<Object?> events = <Object?>[];
  final List<int> pollSequences = <int>[];
  int nextSequence = afterSequence;
  int recoveries = 0;
  PollAnswerKind? previousKind;
  for (final PollAnswer answer in script) {
    pollSequences.add(nextSequence);
    switch (answer.kind) {
      case PollAnswerKind.failure:
        final String message = _readFailureMessage(answer.replyJson);
        events.add(<String, Object?>{_failureField: message});
      case PollAnswerKind.malformed:
        events.add(_malformedEvent);
        events.add(_doneEvent);
      case PollAnswerKind.wholeBatch:
      case PollAnswerKind.batchWithGap:
        final bool hasGap = answer.kind == PollAnswerKind.batchWithGap;
        if (hasGap || previousKind == PollAnswerKind.failure) {
          recoveries += 1;
        }
        final List<Object?> notifications =
            answer.batch!['notifications']! as List<Object?>;
        for (final Object? notification in notifications) {
          events.add(<String, Object?>{
            _dataField: rereadThroughWire(notification),
          });
        }
        nextSequence = readNextSequence(answer, afterSequence: nextSequence);
    }
    previousKind = answer.kind;
  }
  return (
    events: events,
    pollSequences: pollSequences,
    recoveries: recoveries,
  );
}

final class _ScriptedPolls {
  _ScriptedPolls({required this.script});

  final List<PollAnswer> script;
  int answeredPolls = 0;

  String answer(String inputJson) {
    final int pollIndex = answeredPolls;
    answeredPolls += 1;
    if (pollIndex < script.length) {
      return script[pollIndex].replyJson;
    }
    return encodeEventsReply(
      <Object?>[],
      latestSequence: readPolledAfterSequence(inputJson),
    );
  }
}

final class _EventRecorder {
  _EventRecorder({required this.expectedCount});

  final int expectedCount;
  final List<Object?> events = <Object?>[];
  final Completer<void> sawEveryEvent = Completer<void>();

  void recordNotification(ChangeNotification notification) {
    _record(<String, Object?>{
      _dataField: rereadThroughWire(notification.toJson()),
    });
  }

  void recordProblem(Object problem) => _record(_describeProblem(problem));

  void recordDone() => _record(_doneEvent);

  void _record(Object? event) {
    events.add(event);
    if (events.length == expectedCount && !sawEveryEvent.isCompleted) {
      sawEveryEvent.complete();
    }
  }
}

Object? _describeProblem(Object problem) {
  if (problem is NodeCommandFailure) {
    return <String, Object?>{_failureField: problem.message};
  }
  if (problem is FormatException) {
    return _malformedEvent;
  }
  return 'unexpected: $problem';
}

int _readPollSequence(RecordedExchange exchange) {
  final JsonObject poll = decodeObject(jsonDecode(exchange.inputJson));
  return poll['after']! as int;
}

void _ignorePoll() {}

void main() {
  test('test_poll_while_listened_property_follows_the_feed_model', () async {
    final Random random = seededRandom(_firstSeed);

    for (int i = 0; i < _modelIterations; i += 1) {
      final int afterSequence = randomCount(random);
      final List<PollAnswer> script = randomPollScript(
        random,
        afterSequence: afterSequence,
      );
      final _FeedModel model = _modelFeed(script, afterSequence);
      final ScriptedNodeTransport transport = ScriptedNodeTransport(
        answer: _ScriptedPolls(script: script).answer,
      );
      int recoveries = 0;
      final _EventRecorder recorder = _EventRecorder(
        expectedCount: model.events.length,
      );

      final StreamSubscription<ChangeNotification> subscription =
          NodeChangeFeed(
                channel: NodeCommandChannel(transport: transport),
                retryDelay: Duration.zero,
                onRecovered: () => recoveries += 1,
                onPolled: _ignorePoll,
              )
              .watchChanges(afterSequence: afterSequence)
              .listen(
                recorder.recordNotification,
                onError: recorder.recordProblem,
                onDone: recorder.recordDone,
              );
      await recorder.sawEveryEvent.future.timeout(_feedPatience);
      await subscription.cancel();

      expect(recorder.events, equals(model.events));
      expect(recoveries, model.recoveries);
      final List<int> pollSequences = <int>[];
      for (int poll = 0; poll < script.length; poll += 1) {
        pollSequences.add(_readPollSequence(transport.exchanges[poll]));
      }
      expect(pollSequences, model.pollSequences);
    }
  });
}
