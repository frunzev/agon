import 'dart:math';

import 'package:agent_orchestration/features/tasks/run_task/run_summary.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/run.dart';
import 'package:agent_orchestration/shared/data/models/task.dart';
import 'package:agent_orchestration/shared/data/models/workflow.dart';
import 'package:agent_orchestration/shared/presentation/run_text.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../shared/bridge/support/hostile_texts.dart';
import '../../../support/gallery/gallery_moments.dart';
import '../../../support/gallery/gallery_tasks.dart';
import '../../../support/gallery/gallery_workflows.dart';
import '../../../support/random_inputs.dart';
import 'support/random_shown_runs.dart';

const String _separator = ' · ';

Run _randomRun(Random random, Task task) {
  return buildShownRun(
    random,
    runId: const RunId('summary-run'),
    taskId: task.id,
    steps: randomOneAgentSteps(random, galleryNow),
    now: galleryNow,
  );
}

Run _queue(Run run) {
  return run.withProgress(
    nextStatus: RunStatus.queued,
    nextSteps: run.steps,
    nextFinishedAt: null,
  );
}

void main() {
  test('test_describe_run_summary_property_run_project_then_timing', () {
    final Random random = seededRandom(115501);
    for (int i = 0; i < propertyIterations; i += 1) {
      final Task task = pickOne(random, galleryTasks);
      final Run run = _randomRun(random, task);
      final Workflow? workflow = pickOne(random, <Workflow?>[
        null,
        ...galleryWorkflows,
      ]);
      final String projectName = randomHostileText(random);

      final String summary = describeRunSummary(
        run: run,
        workflow: workflow,
        projectName: projectName,
        now: galleryNow,
      );

      final String runName = '${workflow?.name ?? 'Run'} #${run.number}';
      expect(summary, startsWith('$runName$_separator$projectName'));
      if (run.status != RunStatus.queued) {
        expect(summary, endsWith(describeRunTiming(run, galleryNow)));
      }
    }
  });

  test('test_describe_run_summary_property_queued_runs_wait', () {
    final Random random = seededRandom(115502);
    for (int i = 0; i < propertyIterations; i += 1) {
      final Task task = pickOne(random, galleryTasks);
      final Run run = _queue(_randomRun(random, task));
      final String projectName = randomWordPhrase(random);

      final String summary = describeRunSummary(
        run: run,
        workflow: null,
        projectName: projectName,
        now: galleryNow,
      );

      final String prefix =
          'Run #${run.number}$_separator$projectName$_separator';
      final String timing = summary.substring(prefix.length);
      expect(timing, startsWith('waiting'));
      expect(timing, isNot(contains(' ago')));
    }
  });

  test('test_describe_run_summary_property_a_run_queued_just_now_waits', () {
    final Random random = seededRandom(115503);
    for (int i = 0; i < propertyIterations; i += 1) {
      final Task task = pickOne(random, galleryTasks);
      final Run run = _queue(_randomRun(random, task));
      final Duration age = Duration(
        seconds: random.nextInt(Duration.secondsPerMinute),
      );

      final String summary = describeRunSummary(
        run: run,
        workflow: null,
        projectName: randomWordPhrase(random),
        now: run.startedAt.add(age),
      );

      expect(summary, endsWith('${_separator}waiting'));
    }
  });
}
