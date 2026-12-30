import 'dart:math';

import 'package:agent_orchestration/features/tasks/run_task/conversation_view.dart';
import 'package:agent_orchestration/features/tasks/run_task/file_change_view.dart';
import 'package:agent_orchestration/features/tasks/run_task/step_conversation_entries.dart';
import 'package:agent_orchestration/features/tasks/run_task/tool_step_view.dart';
import 'package:agent_orchestration/shared/data/models/tool_activity.dart';
import 'package:agent_orchestration/shared/widgets/clickable.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../shared/chat/support/random_chat_conversations.dart';
import '../../../shared/data/rules/support/random_file_patches.dart';
import '../../../support/form_finders.dart';
import '../../../support/picture_samples.dart';
import '../../../support/random_inputs.dart';
import 'support/random_step_conversations.dart';
import 'support/random_tool_answers.dart';

const int _largestEntryCount = 4;
const String _repositoryFolder = 'api';

typedef _FileWork = ({
  StepConversationEntry entry,
  ToolAnswer answer,
  FileDiff diff,
  String shownPath,
});

_FileWork _randomFileWork(Random random, int index) {
  final String shownPath = 'lib/file_$index.dart';
  final FileDiff diff = randomFileDiff(
    random,
    path: '$_repositoryFolder/$shownPath',
  );
  final ToolAnswer answer = randomAnswerWith(random, <FileDiff>[diff]);
  final StepConversationEntry entry = random.nextBool()
      ? LoneToolOutputEntry(answer: answer)
      : randomCallAnsweredWith(random, answer);
  return (entry: entry, answer: answer, diff: diff, shownPath: shownPath);
}

List<_FileWork> _randomFileWorks(Random random) {
  final int count = 1 + random.nextInt(_largestEntryCount);
  return <_FileWork>[
    for (int index = 0; index < count; index += 1)
      _randomFileWork(random, index),
  ];
}

Future<void> _pumpFileWorks(
  WidgetTester tester,
  Random random, {
  required List<_FileWork> works,
  required List<String> openedPaths,
}) {
  final ConversationScene scene = randomConversationScene(random);
  return pumpChatWidget(
    tester,
    size: tallChatWindow,
    child: ConversationView(
      run: scene.run,
      entries: <StepConversationEntry>[
        for (final _FileWork work in works) work.entry,
      ],
      step: pickOne(random, scene.run.steps),
      runnerName: 'mac-studio',
      currentAction: null,
      onFileOpened: openedPaths.add,
      readPicture: readSamplePicture,
    ),
  );
}

void main() {
  testWidgets('test_conversation_view_property_file_names_open_their_file', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(84006);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final List<_FileWork> works = _randomFileWorks(random);
      final List<String> openedPaths = <String>[];
      await _pumpFileWorks(
        tester,
        random,
        works: works,
        openedPaths: openedPaths,
      );

      expect(find.byType(FileChangeView), findsNWidgets(works.length));
      for (final _FileWork work in works) {
        final Finder link = find.widgetWithText(Clickable, work.shownPath);
        if (work.diff.kind == FileDiffKind.deleted) {
          expect(link, findsNothing);
          continue;
        }
        openedPaths.clear();
        await tapVisible(tester, link);
        expect(openedPaths, <String>[work.diff.path]);
      }
      expect(tester.takeException(), isNull);
    }
  });

  testWidgets('test_conversation_view_property_failed_changes_say_so', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(84007);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final List<_FileWork> works = _randomFileWorks(random);
      await _pumpFileWorks(
        tester,
        random,
        works: works,
        openedPaths: <String>[],
      );

      expect(
        <String>[
          for (final ToolStepView step in tester.widgetList<ToolStepView>(
            find.byType(ToolStepView),
          ))
            step.line.text,
        ],
        <String>[
          for (final _FileWork work in works)
            if (work.answer.line.isError) work.answer.line.text,
        ],
      );
    }
  });
}
