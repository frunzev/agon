import 'dart:math';

import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/run.dart';
import 'package:agent_orchestration/shared/data/models/runner.dart';
import 'package:agent_orchestration/shared/data/models/task.dart';
import 'package:agent_orchestration/shared/data/models/workflow.dart';
import 'package:agent_orchestration/shared/data/rules/run_step_agents.dart';
import 'package:agent_orchestration/shared/parts/status_labels.dart';
import 'package:agent_orchestration/shared/widgets/status_label.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../support/gallery/gallery_runs.dart';
import '../../support/gallery/gallery_tasks.dart';
import '../../support/gallery/gallery_workflows.dart';
import '../../support/random_inputs.dart';
import '../../support/random_workflows.dart';

void main() {
  test('test_find_step_target_property_agent_target_or_task_target', () {
    final Random random = seededRandom(6010);

    for (int i = 0; i < propertyIterations; i += 1) {
      final Run run = pickOne(random, galleryRuns);
      final RunStep step = pickOne(random, run.steps);
      final Task task = pickOne(random, galleryTasks);
      final Workflow? workflow = random.nextBool()
          ? null
          : keepRandomAgents(random, galleryWorkflows.first);
      final RunnerTarget target = findStepTarget(
        step: step,
        task: task,
        workflow: workflow,
      );

      final WorkflowAgentId? agentId = step.agentId;
      final WorkflowAgent? agent = agentId == null
          ? null
          : workflow?.findAgentIfPresent(agentId);
      expect(target, agent?.runsOn ?? task.runsOn);
    }
  });

  test('test_status_label_builders_property_failures_are_danger', () {
    for (final TaskStatus status in TaskStatus.values) {
      final StatusLabel task = buildTaskStatusLabel(status);
      final StatusLabel job = buildJobLastRunLabel(status);
      expect(task.tone == StatusTone.danger, status == TaskStatus.failed);
      expect(job.tone == StatusTone.danger, status == TaskStatus.failed);
    }
    for (final StepStatus status in StepStatus.values) {
      final StatusLabel step = buildStepStatusLabel(status);
      expect(step.tone == StatusTone.danger, status == StepStatus.failed);
    }
  });
}
