import 'dart:math';

import 'package:agent_orchestration/features/projects/push_changes/kept_branch_text.dart';
import 'package:agent_orchestration/shared/data/models/approval.dart';
import 'package:agent_orchestration/shared/data/models/person_step.dart';
import 'package:agent_orchestration/shared/data/models/project.dart';
import 'package:agent_orchestration/shared/data/models/run.dart';
import 'package:agent_orchestration/shared/data/models/task.dart';
import 'package:agent_orchestration/shared/data/rules/kept_branches.dart';
import 'package:agent_orchestration/shared/navigation/app_navigation.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/fakes.dart';
import '../../../support/random_inputs.dart';
import '../../../support/recording_native_windows.dart';
import '../../../support/run_window_harness.dart';
import 'support/decided_pushes.dart';
import 'support/run_page_retry_harness.dart';
import 'support/task_run_screen_scenes.dart';

const int _mostDecisionsPerRepository = 2;

List<ApprovalRequest> _randomPushDecisions(
  Random random, {
  required Run run,
  required Task task,
}) {
  final Project project = buildGalleryDependencies().projectRepository
      .findProject(task.projectId);
  final List<ApprovalRequest> approvals = <ApprovalRequest>[];
  for (final Repository repository in project.repositories) {
    final int count = random.nextInt(_mostDecisionsPerRepository + 1);
    for (int i = 0; i < count; i += 1) {
      final int index = approvals.length;
      final int phraseLength = randomWordPhrase(random).length;
      approvals.add(
        buildDecidedPush(
          random,
          run: run,
          repository: repository.address,
          branch: 'task/kept-$index-$phraseLength',
          index: index,
        ),
      );
    }
  }
  return approvals;
}

typedef _BranchScene = ({RunPageScene scene, List<KeptBranch> kept});

_BranchScene _randomBranchScene(Random random) {
  final Task task = pickOne(random, listGalleryWork());
  final Run run = randomRunOfTask(random, task: task);
  final List<ApprovalRequest> approvals = _randomPushDecisions(
    random,
    run: run,
    task: task,
  );
  final RunPageScene scene = buildRunPageScene(
    run: run,
    openSteps: const <OpenPersonStep>[],
    approvals: approvals,
  );
  return (
    scene: scene,
    kept: findKeptBranches(run: run, approvals: approvals),
  );
}

void _expectKeptBranches(List<KeptBranch> kept) {
  for (final KeptBranch branch in kept) {
    expect(
      find.textContaining(branch.branch, findRichText: true),
      findsOneWidget,
    );
  }
}

_BranchScene _randomSceneWithKeptWork(Random random) {
  while (true) {
    final _BranchScene branchScene = _randomBranchScene(random);
    if (branchScene.kept.isNotEmpty) {
      return branchScene;
    }
  }
}

Future<AppNavigation> _openBranchRunPage(
  WidgetTester tester,
  Random random,
  _BranchScene branchScene,
) {
  return openRunPage(
    tester,
    random: random,
    dependencies: branchScene.scene.dependencies,
    runId: branchScene.scene.run.id,
  );
}

void main() {
  testWidgets('test_task_run_screen_build_property_names_each_kept_branch', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(115801);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final _BranchScene branchScene = _randomBranchScene(random);
      await _openBranchRunPage(tester, random, branchScene);

      final bool isKept = branchScene.kept.isNotEmpty;
      expect(find.text(keptBranchesTitle), findsNWidgets(isKept ? 1 : 0));
      _expectKeptBranches(branchScene.kept);
      expect(
        branchScene.scene.run.status == RunStatus.done || !isKept,
        isTrue,
      );
    }
  });

  testWidgets(
    'test_task_run_screen_build_property_window_names_kept_branches',
    (WidgetTester tester) async {
      final Random random = seededRandom(115802);

      for (int i = 0; i < widgetPropertyIterations; i += 1) {
        final _BranchScene branchScene = _randomSceneWithKeptWork(random);
        await pumpRunWindow(
          tester,
          runId: branchScene.scene.run.id,
          dependencies: branchScene.scene.dependencies,
          onTopSwitch: RecordingOnTopSwitch(),
        );

        expect(find.text(keptBranchesTitle), findsOneWidget);
        _expectKeptBranches(branchScene.kept);
        expect(tester.takeException(), isNull);
      }
    },
  );
}
