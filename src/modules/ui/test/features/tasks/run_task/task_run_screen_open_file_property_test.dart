import 'dart:math';

import 'package:agent_orchestration/features/tasks/run_task/task_file_panel.dart';
import 'package:agent_orchestration/shared/data/models/approval.dart';
import 'package:agent_orchestration/shared/data/models/person_step.dart';
import 'package:agent_orchestration/shared/data/models/run.dart';
import 'package:agent_orchestration/shared/data/models/tool_activity.dart';
import 'package:agent_orchestration/shared/widgets/clickable.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../shared/data/rules/support/random_file_patches.dart';
import '../../../support/app_harness.dart';
import '../../../support/form_finders.dart';
import '../../../support/gallery/gallery_moments.dart';
import '../../../support/random_inputs.dart';
import '../../../support/run_copies.dart';
import 'support/run_page_retry_harness.dart';
import 'support/task_run_screen_scenes.dart';

const String _repositoryFolder = 'app';

Run _randomRunChanging(Random random, String taskPath) {
  final Run run = randomRunOfTask(
    random,
    task: pickOne(random, listGalleryWork()),
  );
  final ToolOutput change = ToolOutput(
    callId: 'change',
    text: randomText(random),
    fileDiffs: <FileDiff>[
      FileDiff(
        path: taskPath,
        kind: pickOne(random, <FileDiffKind>[
          FileDiffKind.created,
          FileDiffKind.updated,
        ]),
        patch: randomFilePatch(random).patch,
      ),
    ],
  );
  return copyRunWithLog(run, <LogLine>[
    for (final RunStep step in run.steps)
      LogLine(
        at: galleryNow,
        stepName: step.name,
        text: 'Changed a file',
        isError: false,
        toolActivity: change,
      ),
  ]);
}

void main() {
  testWidgets(
    'test_task_run_screen_open_file_property_shows_it_until_closed',
    (WidgetTester tester) async {
      final Random random = seededRandom(115706);

      for (int i = 0; i < widgetPropertyIterations; i += 1) {
        final String shownPath = 'lib/file_$i.dart';
        final String taskPath = '$_repositoryFolder/$shownPath';
        final RunPageScene scene = buildRunPageScene(
          run: _randomRunChanging(random, taskPath),
          openSteps: const <OpenPersonStep>[],
          approvals: const <ApprovalRequest>[],
        );
        await tester.pumpWidget(const SizedBox.shrink());
        await openRunPage(
          tester,
          random: random,
          dependencies: scene.dependencies,
          runId: scene.run.id,
        );
        expect(find.byType(TaskFilePanel), findsNothing);

        await tapVisible(tester, find.widgetWithText(Clickable, shownPath));
        await pumpFrames(tester);

        final TaskFilePanel panel = tester.widget(find.byType(TaskFilePanel));
        expect(panel.taskPath, taskPath);
        expect(panel.shownPath, shownPath);

        await tapVisible(tester, find.byTooltip(closeFileLabel));
        await pumpFrames(tester);
        expect(find.byType(TaskFilePanel), findsNothing);
        expect(tester.takeException(), isNull);
      }
    },
  );
}
