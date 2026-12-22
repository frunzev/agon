import 'dart:async';
import 'dart:math';

import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/data/app_dependencies.dart';
import 'package:agent_orchestration/data/fakes.dart';
import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/data/models/project.dart';
import 'package:agent_orchestration/data/repository/people_facing_refusal.dart';
import 'package:agent_orchestration/screens/projects/first_project_gate.dart';
import 'package:agent_orchestration/screens/projects/first_project_views.dart';
import 'package:agent_orchestration/screens/task_form/submit_refusal.dart';
import 'package:agent_orchestration/widgets/page_header.dart';

import '../../support/app_harness.dart';
import '../../support/fake_task_work_links.dart';
import '../../support/random_inputs.dart';
import '../../support/widget_harness.dart';

const String _workText = 'The work form';
const int _largestRebuildCount = 5;
const int _largestRefusalCount = 3;

final class _ScriptedProjectMaking {
  _ScriptedProjectMaking({
    required this.dependencies,
    required this.refusalsLeft,
  });

  final AppDependencies dependencies;
  int refusalsLeft;
  int callCount = 0;
  Completer<void>? pendingFinish;

  Future<Project> makeProject() async {
    callCount += 1;
    final Completer<void>? finish = pendingFinish;
    if (finish != null) {
      await finish.future;
    }
    if (refusalsLeft > 0) {
      refusalsLeft -= 1;
      throw PeopleFacingRefusal('No room for project $callCount');
    }
    return await dependencies.projectRepository.createProject(
      ProjectDraft(
        workspaceId: _currentWorkspaceId(dependencies),
        name: 'made-$callCount',
        repositories: const <Repository>[],
        approvalPolicy: null,
      ),
    );
  }
}

final class _RecordedBack {
  int pressCount = 0;

  void press() {
    pressCount += 1;
  }
}

WorkspaceId _currentWorkspaceId(AppDependencies dependencies) {
  return dependencies.workspaceRepository.currentWorkspace().id;
}

List<Project> _listCurrentProjects(AppDependencies dependencies) {
  return dependencies.projectRepository.listProjects(
    _currentWorkspaceId(dependencies),
  );
}

AppDependencies _buildEmptyWorkspaceDependencies() {
  final AppDependencies gallery = buildGalleryDependencies();
  return replaceRepositories(
    gallery,
    projectRepository: buildProjectRepositoryOver(gallery, const <Project>[]),
  );
}

Future<_ScriptedProjectMaking> _startOnEmptyWorkspace(
  WidgetTester tester, {
  required int refusals,
}) async {
  final _ScriptedProjectMaking making = _ScriptedProjectMaking(
    dependencies: _buildEmptyWorkspaceDependencies(),
    refusalsLeft: refusals,
  );
  await tester.pumpWidget(const SizedBox.shrink());
  return making;
}

Widget _buildWork(BuildContext context) {
  return const Text(_workText);
}

Future<void> _pumpGate(
  WidgetTester tester, {
  required AppDependencies dependencies,
  required _ScriptedProjectMaking making,
  required _RecordedBack back,
}) async {
  useViewSize(tester, phoneSize);
  await tester.pumpWidget(
    wrapInApp(
      FirstProjectGate(
        makeProject: making.makeProject,
        projectRepository: dependencies.projectRepository,
        workspaceRepository: dependencies.workspaceRepository,
        backLink: BackLink(label: 'Tasks', onPressed: back.press),
        buildWork: _buildWork,
      ),
      platform: phonePlatform,
    ),
  );
  await tester.pump();
}

Future<void> _tapTryAgain(WidgetTester tester) async {
  await tester.tap(find.text(tryAgainLabel));
  await tester.pump();
  await tester.pump();
}

void main() {
  testWidgets('test_first_project_gate_property_one_project_on_rebuilds', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(54001);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final _ScriptedProjectMaking making = await _startOnEmptyWorkspace(
        tester,
        refusals: 0,
      );

      final int rebuildCount = 1 + random.nextInt(_largestRebuildCount);
      for (int rebuild = 0; rebuild < rebuildCount; rebuild += 1) {
        await _pumpGate(
          tester,
          dependencies: making.dependencies,
          making: making,
          back: _RecordedBack(),
        );
      }

      expect(making.callCount, 1);
      expect(_listCurrentProjects(making.dependencies), hasLength(1));
      expect(find.text(_workText), findsOneWidget);
    }
  });

  testWidgets('test_first_project_gate_property_existing_project_makes_none', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(54002);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final AppDependencies dependencies = buildGalleryDependencies();
      final List<Project> before = _listCurrentProjects(dependencies);
      final _ScriptedProjectMaking making = _ScriptedProjectMaking(
        dependencies: dependencies,
        refusalsLeft: random.nextInt(_largestRefusalCount),
      );
      await tester.pumpWidget(const SizedBox.shrink());

      await _pumpGate(
        tester,
        dependencies: dependencies,
        making: making,
        back: _RecordedBack(),
      );

      expect(making.callCount, 0);
      expect(_listCurrentProjects(dependencies), before);
      expect(find.text(_workText), findsOneWidget);
      expect(find.text(makingFirstProjectTitle), findsNothing);
    }
  });

  testWidgets('test_first_project_gate_property_refusal_then_try_again', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(54003);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final AppDependencies dependencies = _buildEmptyWorkspaceDependencies();
      final int refusalCount = 1 + random.nextInt(_largestRefusalCount);
      final _ScriptedProjectMaking making = _ScriptedProjectMaking(
        dependencies: dependencies,
        refusalsLeft: refusalCount,
      );
      await tester.pumpWidget(const SizedBox.shrink());
      await _pumpGate(
        tester,
        dependencies: dependencies,
        making: making,
        back: _RecordedBack(),
      );

      for (int attempt = 1; attempt <= refusalCount; attempt += 1) {
        await tester.pump();
        expect(find.byType(SubmitRefusalBanner), findsOneWidget);
        expect(find.text('No room for project $attempt'), findsOneWidget);
        expect(find.text(_workText), findsNothing);
        expect(making.callCount, attempt);

        await _tapTryAgain(tester);
      }

      expect(making.callCount, refusalCount + 1);
      expect(_listCurrentProjects(dependencies), hasLength(1));
      expect(find.text(_workText), findsOneWidget);
      expect(find.byType(SubmitRefusalBanner), findsNothing);
    }
  });

  testWidgets('test_first_project_gate_property_work_waits_for_project', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(54004);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final AppDependencies dependencies = _buildEmptyWorkspaceDependencies();
      final _ScriptedProjectMaking making = _ScriptedProjectMaking(
        dependencies: dependencies,
        refusalsLeft: 0,
      );
      final Completer<void> finish = Completer<void>();
      making.pendingFinish = finish;
      final _RecordedBack back = _RecordedBack();
      await tester.pumpWidget(const SizedBox.shrink());
      await _pumpGate(
        tester,
        dependencies: dependencies,
        making: making,
        back: back,
      );

      final int waitingFrames = random.nextInt(_largestRebuildCount);
      for (int frame = 0; frame < waitingFrames; frame += 1) {
        await _pumpGate(
          tester,
          dependencies: dependencies,
          making: making,
          back: back,
        );
        await tester.pump(settleTime);
      }
      expect(making.callCount, 1);
      expect(find.text(makingFirstProjectTitle), findsOneWidget);
      expect(find.text(_workText), findsNothing);
      expect(find.text(tryAgainLabel), findsNothing);
      await tester.tap(find.byType(BackLinkButton));
      expect(back.pressCount, 1);

      finish.complete();
      await tester.pump();
      await tester.pump();

      expect(find.text(_workText), findsOneWidget);
      expect(find.text(makingFirstProjectTitle), findsNothing);
      expect(making.callCount, 1);
    }
  });

  testWidgets('test_first_project_gate_property_vanished_project_waits', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(54005);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final _ScriptedProjectMaking making = await _startOnEmptyWorkspace(
        tester,
        refusals: 0,
      );
      await _pumpGate(
        tester,
        dependencies: making.dependencies,
        making: making,
        back: _RecordedBack(),
      );
      await tester.pump();

      final Project made = _listCurrentProjects(making.dependencies).single;
      await making.dependencies.projectRepository.deleteProject(made.id);
      await tester.pump();

      expect(find.text(_workText), findsNothing);
      expect(find.text(missingFirstProjectTitle), findsOneWidget);
      expect(making.callCount, 1);
      if (random.nextBool()) {
        await _tapTryAgain(tester);
        expect(making.callCount, 2);
        expect(find.text(_workText), findsOneWidget);
      }
    }
  });
}
