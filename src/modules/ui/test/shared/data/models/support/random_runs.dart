import 'dart:math';

import 'package:agent_orchestration/shared/data/models/run.dart';
import 'package:agent_orchestration/shared/data/models/runner.dart';

import '../../../../support/random_inputs.dart';
import '../../../bridge/support/hostile_texts.dart';
import '../../../bridge/support/random_moments.dart';
import '../../../bridge/support/random_typed_values.dart';
import 'random_run_records.dart';

Run buildRandomRun(
  Random random, {
  required int number,
  required RunStatus status,
  required List<RunStep> steps,
  required List<LogLine> log,
  required List<ChatMessage> chat,
}) {
  return Run(
    id: randomRunId(random),
    taskId: randomTaskId(random),
    number: number,
    status: status,
    steps: steps,
    log: log,
    chat: chat,
    failure: random.nextBool() ? null : randomRunFailure(random),
    link: pickOne(random, RunnerLink.values),
    linkLostAt: randomOptionalMoment(random),
    agentSession: randomOptionalHostileText(random),
    worktreeBranch: randomOptionalHostileText(random),
    startedBy: randomDeviceId(random),
    startedAt: randomPreciseMoment(random),
    finishedAt: randomOptionalMoment(random),
    notes: randomRecordsOf(random, randomRunNote),
  );
}
