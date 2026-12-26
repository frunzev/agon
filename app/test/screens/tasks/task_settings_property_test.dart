import 'dart:math';

import 'package:agent_orchestration/data/app_dependencies.dart';
import 'package:agent_orchestration/data/models/project.dart';
import 'package:agent_orchestration/data/models/task.dart';
import 'package:agent_orchestration/data/models/workflow.dart';
import 'package:agent_orchestration/screens/tasks/task_settings.dart';
import 'package:agent_orchestration/shell/app_route.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../support/app_harness.dart';
import '../../support/fakes.dart';
import '../../support/random_inputs.dart';

Future<Task> _createWorkflowTask({
  required Random random,
  required AppDependencies dependencies,
  required Workflow workflow,
}) {
  final List<Project> projects = dependencies.projectRepository.listProjects(
    dependencies.workspaceRepository.currentWorkspace().id,
  );
  final Task example = pickOne(
    random,
    dependencies.taskRepository.listTasks(),
  );
  return dependencies.taskRepository.createTask(
    TaskDraft(
      title: 'Task ${random.nextInt(1 << 30)}',
      details: '',
      projectId: pickOne(random, projects).id,
      doer: WorkflowDoer(workflow.id),
      runsOn: example.runsOn,
      agentPlace: example.agentPlace,
      skills: const [],
      usesAutomaticSkills: random.nextBool(),
      approvalPolicy: null,
    ),
  );
}

void main() {
  testWidgets('test_build_property_a_workflow_task_names_its_workflow', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(1184001);

    for (final Size window in const <Size>[phoneSize, desktopSize]) {
      final AppDependencies dependencies = buildGalleryDependencies();
      final Workflow workflow = pickOne(
        random,
        dependencies.workflowRepository.listWorkflows(),
      );
      final Task task = await _createWorkflowTask(
        random: random,
        dependencies: dependencies,
        workflow: workflow,
      );

      await tester.pumpWidget(const SizedBox.shrink());
      await pumpApp(
        tester,
        size: window,
        route: TaskDetailRoute(task.id),
        dependencies: dependencies,
      );

      final Finder settings = find.byType(TaskSettings);
      final Finder doneBy = find.descendant(
        of: settings,
        matching: find.text('workflow ${workflow.name}'),
      );
      expect(doneBy, findsOneWidget);
      expect(
        find.descendant(of: settings, matching: find.text('Model')),
        findsNothing,
      );
    }
  });
}
