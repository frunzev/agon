import 'dart:math';

import 'package:agent_orchestration/shared/bridge/codecs/json_values.dart';

import '../../support/hostile_texts.dart';
import '../../support/random_account_json.dart';
import '../../support/scripted_node_transport.dart';

const int _largestScriptLength = 8;
const int _largestBatchLength = 3;
const int _mostForgottenChanges = 5;
const int _middleAnswerChoices = 5;

enum PollAnswerKind { failure, wholeBatch, batchWithGap, malformed }

typedef PollAnswer = ({
  PollAnswerKind kind,
  String replyJson,
  JsonObject? batch,
});

PollAnswer _answerWithBatch(
  Random random, {
  required PollAnswerKind kind,
  required int firstSequence,
  required int latestSequence,
}) {
  final List<Object?> notifications = <Object?>[];
  for (int i = firstSequence; i <= latestSequence; i += 1) {
    notifications.add(<String, Object?>{
      'sequence': i,
      'topic': randomChangeTopicJson(random),
    });
  }
  final JsonObject batch = <String, Object?>{
    'notifications': notifications,
    'latest_sequence': latestSequence,
  };
  return (kind: kind, replyJson: encodeSuccessReply(batch), batch: batch);
}

PollAnswer _randomWholeBatch(
  Random random, {
  required int afterSequence,
  required int leastNotifications,
}) {
  final int count =
      leastNotifications + random.nextInt(_largestBatchLength + 1);
  return _answerWithBatch(
    random,
    kind: PollAnswerKind.wholeBatch,
    firstSequence: afterSequence + 1,
    latestSequence: afterSequence + count,
  );
}

PollAnswer _randomBatchOfForgetfulServer(
  Random random, {
  required int afterSequence,
}) {
  final int firstKeptSequence =
      afterSequence + 2 + random.nextInt(_mostForgottenChanges);
  return _answerWithBatch(
    random,
    kind: PollAnswerKind.batchWithGap,
    firstSequence: firstKeptSequence,
    latestSequence: firstKeptSequence + random.nextInt(_largestBatchLength),
  );
}

PollAnswer _randomBatchOfServerBehind(
  Random random, {
  required int afterSequence,
}) {
  final int latestSequence = random.nextInt(afterSequence);
  return _answerWithBatch(
    random,
    kind: PollAnswerKind.batchWithGap,
    firstSequence: latestSequence + 1,
    latestSequence: latestSequence,
  );
}

PollAnswer _randomMiddleAnswer(Random random, {required int afterSequence}) {
  switch (random.nextInt(_middleAnswerChoices)) {
    case 0:
      return (
        kind: PollAnswerKind.failure,
        replyJson: encodeErrorReply(randomHostileText(random)),
        batch: null,
      );
    case 1:
      return _randomBatchOfForgetfulServer(
        random,
        afterSequence: afterSequence,
      );
    case 2 when afterSequence > 0:
      return _randomBatchOfServerBehind(random, afterSequence: afterSequence);
    default:
      return _randomWholeBatch(
        random,
        afterSequence: afterSequence,
        leastNotifications: 0,
      );
  }
}

PollAnswer _randomLastAnswer(Random random, {required int afterSequence}) {
  if (random.nextBool()) {
    return (
      kind: PollAnswerKind.malformed,
      replyJson: encodeSuccessReply(<String, Object?>{
        'notifications': randomHostileText(random),
      }),
      batch: null,
    );
  }
  return _randomWholeBatch(
    random,
    afterSequence: afterSequence,
    leastNotifications: 1,
  );
}

int readNextSequence(PollAnswer answer, {required int afterSequence}) {
  final Object? latestSequence = answer.batch?['latest_sequence'];
  return latestSequence as int? ?? afterSequence;
}

List<PollAnswer> randomPollScript(
  Random random, {
  required int afterSequence,
}) {
  final List<PollAnswer> script = <PollAnswer>[];
  final int middleLength = random.nextInt(_largestScriptLength);
  int nextSequence = afterSequence;
  for (int i = 0; i < middleLength; i += 1) {
    final PollAnswer answer = _randomMiddleAnswer(
      random,
      afterSequence: nextSequence,
    );
    script.add(answer);
    nextSequence = readNextSequence(answer, afterSequence: nextSequence);
  }
  script.add(_randomLastAnswer(random, afterSequence: nextSequence));
  return script;
}
