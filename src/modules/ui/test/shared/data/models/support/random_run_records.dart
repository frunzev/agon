import 'dart:math';

import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/run.dart';

import '../../../../support/random_inputs.dart';
import '../../../bridge/support/hostile_texts.dart';
import '../../../bridge/support/random_moments.dart';
import '../../../bridge/support/random_typed_values.dart';
import 'random_tool_activities.dart';

const int _largestRecordCount = 5;

typedef BuildEarlierRounds = List<EarlierRound> Function(Random random);

List<Element> randomRecordsOf<Element>(
  Random random,
  Element Function(Random random) buildRecord,
) {
  final List<Element> records = <Element>[];
  final int count = random.nextInt(_largestRecordCount);
  for (int i = 0; i < count; i += 1) {
    records.add(buildRecord(random));
  }
  return records;
}

EarlierRound randomEarlierRound(Random random) {
  return EarlierRound(
    status: pickOne(random, StepStatus.values),
    startedAt: randomOptionalMoment(random),
    finishedAt: randomOptionalMoment(random),
    result: randomOptionalHostileText(random),
    outcome: randomOptionalHostileText(random),
  );
}

List<EarlierRound> randomFewEarlierRounds(Random random) {
  return randomRecordsOf(random, randomEarlierRound);
}

RunStep buildRunStepWithRandomProgress(
  Random random, {
  required String name,
  required WorkflowAgentId? agentId,
  required BuildEarlierRounds buildEarlierRounds,
}) {
  return RunStep(
    name: name,
    agentId: agentId,
    runner: random.nextBool() ? null : randomDeviceId(random),
    status: pickOne(random, StepStatus.values),
    startedAt: randomOptionalMoment(random),
    finishedAt: randomOptionalMoment(random),
    result: randomOptionalHostileText(random),
    outcome: randomOptionalHostileText(random),
    loopSource: randomOptionalHostileText(random),
    earlierRounds: buildEarlierRounds(random),
  );
}

RunStep randomRunStep(Random random) {
  final String name = randomHostileText(random);
  final WorkflowAgentId? agentId = random.nextBool()
      ? null
      : WorkflowAgentId(randomHostileText(random));
  return buildRunStepWithRandomProgress(
    random,
    name: name,
    agentId: agentId,
    buildEarlierRounds: randomFewEarlierRounds,
  );
}

LogLine randomLogLine(Random random) {
  return LogLine(
    at: randomPreciseMoment(random),
    stepName: randomHostileText(random),
    text: randomHostileText(random),
    isError: random.nextBool(),
    toolActivity: randomToolActivity(random),
  );
}

ChatMessage randomChatMessage(Random random) {
  return ChatMessage(
    at: randomPreciseMoment(random),
    author: pickOne(random, ChatAuthor.values),
    text: randomHostileText(random),
    isError: random.nextBool(),
    waitingToSend: random.nextBool(),
  );
}

RunNote randomRunNote(Random random) {
  return RunNote(
    at: randomPreciseMoment(random),
    text: randomHostileText(random),
  );
}

RunFailure randomRunFailure(Random random) {
  return RunFailure(
    stepName: randomHostileText(random),
    runner: random.nextBool() ? null : randomDeviceId(random),
    reason: randomHostileText(random),
    retryRunsOnSameRunner: random.nextBool(),
  );
}
