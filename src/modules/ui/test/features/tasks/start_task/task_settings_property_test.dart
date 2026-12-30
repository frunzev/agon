import 'dart:math';

import 'package:agent_orchestration/features/main_window/windows/app_window_list.dart';
import 'package:agent_orchestration/features/tasks/start_task/task_settings.dart';
import 'package:agent_orchestration/shared/data/app_dependencies.dart';
import 'package:agent_orchestration/shared/data/models/project.dart';
import 'package:agent_orchestration/shared/data/models/task.dart';
import 'package:agent_orchestration/shared/data/models/workflow.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:agent_orchestration/shared/widgets/forms/form_field_block.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/app_harness.dart';
import '../../../support/fakes.dart';
import '../../../support/gallery/gallery_identifiers.dart';
import '../../../support/random_inputs.dart';
import '../../../support/widget_harness.dart';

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

  testWidgets('test_build_fields_property_a_new_window_shows_two_columns', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(1184002);
    final double firstWidth = mainWindowShape.size.width;
    final List<double> widths = <double>[
      firstWidth,
      for (int i = 1; i < widgetPropertyIterations; i += 1)
        randomWidth(random, least: firstWidth, most: widestWidth),
    ];

    for (final double width in widths) {
      await tester.pumpWidget(const SizedBox.shrink());
      await pumpApp(
        tester,
        size: Size(width, desktopHeight),
        route: const TaskDetailRoute(GalleryTaskIds.cleanUpBranches),
        dependencies: buildGalleryDependencies(),
      );

      final Finder choices = find.descendant(
        of: find.byType(TaskSettings),
        matching: find.byType(FormFieldBlock),
      );
      final int pairCount = choices.evaluate().length ~/ 2;
      expect(pairCount, isPositive);
      for (int pair = 0; pair < pairCount; pair += 1) {
        final Offset start = tester.getTopLeft(choices.at(pair * 2));
        final Offset end = tester.getTopLeft(choices.at(pair * 2 + 1));
        expect(end.dy, start.dy, reason: 'width $width');
        expect(end.dx, greaterThan(start.dx), reason: 'width $width');
      }
    }
  });
}
