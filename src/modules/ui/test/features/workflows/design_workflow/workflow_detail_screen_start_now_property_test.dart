import 'dart:math';

import 'package:agent_orchestration/features/workflows/design_workflow/workflow_quick_start.dart';
import 'package:agent_orchestration/shared/data/app_dependencies.dart';
import 'package:agent_orchestration/shared/data/models/task.dart';
import 'package:agent_orchestration/shared/data/models/workflow.dart';
import 'package:agent_orchestration/shared/navigation/app_navigation.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:agent_orchestration/shared/widgets/app_button.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/app_harness.dart';
import '../../../support/changed_workflows.dart';
import '../../../support/fakes.dart';
import '../../../support/list_harness.dart';
import '../../../support/random_inputs.dart';
import '../../../support/random_signature_workflows.dart';
import '../../../support/widget_harness.dart';
import 'support/signature_state_task_repositories.dart';
import 'workflow_detail_scene.dart';

typedef _SignatureStateApp = ({
  AppDependencies dependencies,
  FakeWorkflowRepository flows,
  WorkflowInSignatureState choice,
});

_SignatureStateApp _buildSignatureStateApp(Random random) {
  final SignatureStateRepositories repositories =
      buildRandomSignatureStateRepositories(random);
  final AppDependencies dependencies = replaceRepositories(
    buildDependenciesWithProjects(oneDetailProject),
    workflowRepository: repositories.flows,
    taskRepository: repositories.tasks,
  );
  return (
    dependencies: dependencies,
    flows: repositories.flows,
    choice: pickOne(random, repositories.choices),
  );
}

Size _randomWindowSize(Random random) {
  final double width = randomWidth(
    random,
    least: narrowestWidth,
    most: widestWidth,
  );
  return Size(width, desktopHeight);
}

Future<AppNavigation> _openWorkflowPage(
  WidgetTester tester, {
  required Random random,
  required AppDependencies dependencies,
  required Workflow workflow,
}) {
  return pumpApp(
    tester,
    size: _randomWindowSize(random),
    route: WorkflowDetailRoute(workflow.id),
    dependencies: dependencies,
  );
}

Finder _findStartNow() => find.widgetWithText(AppButton, startNowLabel);

bool _isStartNowOffered() {
  return _findStartNow().evaluate().isNotEmpty;
}

void main() {
  testWidgets('test_workflow_detail_screen_build_property_start_now_needs_'
      'a_signed_version', (WidgetTester tester) async {
    final Random random = seededRandom(68701);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final _SignatureStateApp app = _buildSignatureStateApp(random);
      final AppNavigation navigation = await _openWorkflowPage(
        tester,
        random: random,
        dependencies: app.dependencies,
        workflow: app.choice.workflow,
      );

      final bool hasSignedVersion =
          app.choice.state != SignatureState.notSignedYet;
      expect(tester.takeException(), isNull);
      expect(_isStartNowOffered(), hasSignedVersion);
      if (hasSignedVersion) {
        await tester.ensureVisible(_findStartNow());
        await tester.tap(_findStartNow());
        await pumpFrames(tester);
      }

      final List<Task> tasks = app.dependencies.taskRepository.listTasks();
      expect(tasks.length, hasSignedVersion ? 1 : 0);
      expect(navigation.currentRoute is TaskRunRoute, hasSignedVersion);
    }
  });

  testWidgets('test_workflow_detail_screen_build_property_signing_the_'
      'change_keeps_start_now', (WidgetTester tester) async {
    final Random random = seededRandom(68702);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final _SignatureStateApp app = _buildSignatureStateApp(random);
      if (app.choice.state != SignatureState.changedNotSigned) {
        continue;
      }
      await _openWorkflowPage(
        tester,
        random: random,
        dependencies: app.dependencies,
        workflow: app.choice.workflow,
      );
      expect(_isStartNowOffered(), isTrue);

      await app.flows.signWorkflow(app.choice.workflow);
      await pumpFrames(tester);

      expect(_isStartNowOffered(), isTrue);
    }
  });

  testWidgets('test_workflow_detail_screen_build_property_an_unsigned_'
      'edit_keeps_start_now', (WidgetTester tester) async {
    final Random random = seededRandom(68703);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final _SignatureStateApp app = _buildSignatureStateApp(random);
      if (!app.choice.isSigned) {
        continue;
      }
      await _openWorkflowPage(
        tester,
        random: random,
        dependencies: app.dependencies,
        workflow: app.choice.workflow,
      );
      expect(_isStartNowOffered(), isTrue);
      final Workflow stored = app.flows.findWorkflow(app.choice.workflow.id);

      await app.flows.saveWorkflow(
        stored.withGraph(
          agents: stored.agents.sublist(0, 1),
          connections: const <AgentConnection>[],
        ),
      );
      await pumpFrames(tester);

      expect(app.flows.findPendingChange(stored.id), isNotNull);
      expect(_isStartNowOffered(), isTrue);
    }
  });
}
