import 'dart:math';

import 'package:agent_orchestration/features/tasks/run_task/message_steps.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/run.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';
import '../../../support/run_copies.dart';
import 'support/timed_run_steps.dart';

const DeviceId _runnerId = DeviceId('runner-1');
const Duration _oneHour = Duration(hours: 1);
const int _mostSteps = 5;

typedef _SharedWork = ({Run run, List<RunStep> atWork, DateTime now});

_SharedWork _randomSharedWork(Random random) {
  final List<RunStep> steps = <RunStep>[];
  final List<RunStep> atWork = <RunStep>[];
  final int stepCount = 1 + random.nextInt(_mostSteps);
  for (int index = 0; index < stepCount; index += 1) {
    final bool isAtWork = random.nextBool();
    final RunStep step = placeStepOnRunner(
      buildTimedStep(
        name: 'step $index',
        status: isAtWork ? StepStatus.running : StepStatus.done,
        startedAt: timelineStart,
        finishedAt: isAtWork ? null : timelineStart.add(_oneHour),
        earlierRounds: const <EarlierRound>[],
      ),
      _runnerId,
    );
    steps.add(step);
    if (isAtWork) {
      atWork.add(step);
    }
  }
  return (
    run: buildTimedRun(steps: steps, status: RunStatus.running),
    atWork: atWork,
    now: timelineStart.add(_oneHour * 2),
  );
}

void main() {
  test('test_find_message_reader_property_the_shown_agent_reads_while_it_'
      'works', () {
    final Random random = seededRandom(20270121);

    for (int i = 0; i < propertyIterations; i += 1) {
      final _SharedWork work = _randomSharedWork(random);
      final RunStep shownStep = pickOne(random, work.run.steps);

      final MessageReader reader = findMessageReader(
        run: work.run,
        shownStep: shownStep,
        now: work.now,
      );

      if (work.atWork.contains(shownStep)) {
        expect(reader.step, same(shownStep));
      } else if (work.atWork.isNotEmpty) {
        expect(reader.step, same(work.atWork.first));
      }
    }
  });

  test('test_find_message_reader_property_it_is_named_only_beside_other_'
      'agents', () {
    final Random random = seededRandom(20270122);

    for (int i = 0; i < propertyIterations; i += 1) {
      final _SharedWork work = _randomSharedWork(random);

      final MessageReader reader = findMessageReader(
        run: work.run,
        shownStep: pickOne(random, work.run.steps),
        now: work.now,
      );

      expect(reader.name, work.atWork.length > 1 ? reader.step.name : isNull);
    }
  });

  test('test_find_step_of_message_property_the_named_agent_shows_it', () {
    final Random random = seededRandom(20270123);

    for (int i = 0; i < propertyIterations; i += 1) {
      final _SharedWork work = _randomSharedWork(random);
      final RunStep namedStep = pickOne(random, work.run.steps);
      final bool isStepKnown = random.nextBool();
      final ChatMessage message = ChatMessage(
        at: work.now,
        author: ChatAuthor.you,
        text: 'Use OAuth',
        isError: false,
        waitingToSend: false,
        forStep: isStepKnown ? namedStep.name : 'a step of another run',
      );

      final RunStep step = findStepOfMessage(run: work.run, message: message);

      final RunStep stepByTime = findMessageStep(
        run: work.run,
        sentAt: work.now,
      );
      expect(step, same(isStepKnown ? namedStep : stepByTime));
    }
  });
}
