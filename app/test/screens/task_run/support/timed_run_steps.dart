import 'dart:math';

import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/data/models/run.dart';
import 'package:agent_orchestration/data/models/runner.dart';

import '../../../support/random_inputs.dart';

const int largestTimedStepCount = 5;
const int _longestSpanSeconds = 600;
const int _longestGapSeconds = 300;

typedef StepSpan = ({DateTime startedAt, DateTime? finishedAt});

final DateTime timelineStart = DateTime.utc(2026, 3, 4, 9);

RunStep buildTimedStep({
  required String name,
  required StepStatus status,
  required DateTime? startedAt,
  required DateTime? finishedAt,
  required List<EarlierRound> earlierRounds,
}) {
  return RunStep(
    name: name,
    agentId: null,
    runner: null,
    status: status,
    startedAt: startedAt,
    finishedAt: finishedAt,
    result: null,
    outcome: null,
    loopSource: null,
    earlierRounds: earlierRounds,
  );
}

EarlierRound buildEarlierRound(DateTime startedAt, DateTime finishedAt) {
  return EarlierRound(
    status: StepStatus.done,
    startedAt: startedAt,
    finishedAt: finishedAt,
    result: null,
    outcome: null,
  );
}

List<StepSpan> randomConsecutiveSpans(Random random, int count) {
  final List<StepSpan> spans = <StepSpan>[];
  DateTime cursor = timelineStart;
  for (int index = 0; index < count; index += 1) {
    final DateTime startedAt = cursor.add(
      Duration(seconds: 1 + random.nextInt(_longestGapSeconds)),
    );
    final DateTime finishedAt = startedAt.add(
      Duration(seconds: random.nextInt(_longestSpanSeconds)),
    );
    final bool isOngoing = index == count - 1 && random.nextBool();
    spans.add((
      startedAt: startedAt,
      finishedAt: isOngoing ? null : finishedAt,
    ));
    cursor = finishedAt;
  }
  return spans;
}

List<RunStep> buildStepsOverSpans(List<StepSpan> spans) {
  return <RunStep>[
    for (int index = 0; index < spans.length; index += 1)
      buildTimedStep(
        name: 'step $index',
        status: spans[index].finishedAt == null
            ? StepStatus.running
            : StepStatus.done,
        startedAt: spans[index].startedAt,
        finishedAt: spans[index].finishedAt,
        earlierRounds: const <EarlierRound>[],
      ),
  ];
}

DateTime randomMomentWithin(Random random, StepSpan span) {
  final DateTime end =
      span.finishedAt ??
      span.startedAt.add(const Duration(seconds: _longestSpanSeconds));
  final int spanSeconds = end.difference(span.startedAt).inSeconds;
  return span.startedAt.add(
    Duration(seconds: random.nextInt(spanSeconds + 1)),
  );
}

Run buildTimedRun({required List<RunStep> steps, required RunStatus status}) {
  return Run(
    id: const RunId('timed-run'),
    taskId: const TaskId('timed-task'),
    number: 1,
    status: status,
    steps: steps,
    log: const <LogLine>[],
    chat: const <ChatMessage>[],
    failure: null,
    link: RunnerLink.direct,
    linkLostAt: null,
    agentSession: null,
    worktreeBranch: null,
    startedBy: const DeviceId('timed-device'),
    startedAt: timelineStart,
    finishedAt: null,
    loopRounds: const <LoopRounds>[],
    notes: const <RunNote>[],
  );
}

RunStatus randomRunStatus(Random random) => pickOne(random, RunStatus.values);
