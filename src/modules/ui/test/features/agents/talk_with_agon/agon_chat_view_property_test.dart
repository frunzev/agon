import 'dart:math';

import 'package:agent_orchestration/features/agents/talk_with_agon/agon_chat_view.dart';
import 'package:agent_orchestration/features/agents/talk_with_agon/agon_message_views.dart';
import 'package:agent_orchestration/features/agents/talk_with_agon/agon_note.dart';
import 'package:agent_orchestration/shared/agon/agon_item.dart';
import 'package:agent_orchestration/shared/agon/agon_stage.dart';
import 'package:agent_orchestration/shared/data/app_dependencies.dart';
import 'package:agent_orchestration/shared/data/models/agon_chat.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/run.dart';
import 'package:agent_orchestration/shared/data/repository/agon_repository.dart';
import 'package:agent_orchestration/shared/presentation/run_text.dart';
import 'package:agent_orchestration/shared/theme/app_theme.dart';
import 'package:agent_orchestration/shared/widgets/app_button.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/fakes.dart';
import '../../../support/random_inputs.dart';
import '../../../support/scripted_agon.dart';
import 'support/fixed_agon_chat.dart';

const String _stoppedWords = 'Agon stopped before it answered';
const DeviceId _device = DeviceId('this-computer');
const int _mostStoppedCommands = 9;

void main() {
  testWidgets('test_build_property_the_turn_of_agon_is_visible', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(90401);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final AgonTurn turn = pickOne(random, AgonTurn.values);
      final String words = 'words ${random.nextInt(1000)}';

      await pumpAgonChat(tester, turn, <ChatMessage>[
        writeAgonChatMessage(ChatAuthor.you, words),
      ]);

      final bool isStopped = turn == AgonTurn.stopped;
      final bool isWorking = turn == AgonTurn.working;
      expect(find.text(words), findsOneWidget);
      expect(
        find.textContaining(_stoppedWords),
        isStopped ? findsOneWidget : findsNothing,
      );
      expect(find.text('Agon'), isWorking ? findsOneWidget : findsNothing);
    }
  });

  testWidgets('test_build_property_a_failure_names_its_reason', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(90407);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final AgonTurn turn = pickOne(random, AgonTurn.values);
      final String? problem = random.nextBool()
          ? 'the model ${random.nextInt(1000)} is not available'
          : null;

      await pumpAgonChat(tester, turn, <ChatMessage>[
        writeAgonChatMessage(ChatAuthor.you, 'hello'),
      ], problem: problem);

      final bool isTold = turn == AgonTurn.stopped && problem != null;
      expect(
        find.textContaining('is not available'),
        isTold ? findsOneWidget : findsNothing,
      );
      if (isTold) {
        expect(find.text(capitalizeFirstLetter(problem)), findsOneWidget);
      }
    }
  });

  testWidgets('test_build_property_answers_without_words_stay_hidden', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(90402);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final String command = 'list_${random.nextInt(1000)}';

      await pumpAgonChat(tester, AgonTurn.answered, <ChatMessage>[
        writeAgonChatMessage(
          ChatAuthor.agent,
          writeAgonReply('', <Map<String, Object?>>[
            <String, Object?>{'command': command},
          ]),
        ),
      ]);

      expect(find.textContaining(command), findsNothing);
      expect(find.text('Agon'), findsNothing);
    }
  });

  testWidgets('test_build_property_tool_use_is_not_told_as_speech', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(90403);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final String toolUse = 'Read notes-${random.nextInt(1000)}.txt';

      await pumpAgonChat(tester, AgonTurn.answered, <ChatMessage>[
        writeAgonChatMessage(ChatAuthor.tool, toolUse),
        writeAgonChatMessage(ChatAuthor.agent, 'It says hello.'),
      ]);

      expect(find.text(toolUse), findsNothing);
      expect(find.text('Agon'), findsOneWidget);
    }
  });

  testWidgets('test_build_property_problems_items_and_answers_show', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(90403);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final int number = random.nextInt(1000);
      final AgonItem item = AgonItem(
        kind: pickOne(random, AgonItemKind.values),
        id: 'id-$number',
        title: 'item $number',
      );
      final AgonNote results = AgonResultsNote(<AgonResult>[
        AgonResult(command: 'open', item: item, reply: null, problem: null),
        AgonResult(
          command: 'fly',
          item: null,
          reply: null,
          problem: 'problem $number',
        ),
      ]);
      final AgonNote taskAnswer = TaskAnswerNote(
        taskTitle: 'task $number',
        answer: 'secret $number',
      );

      final List<AgonItem> openedItems = await pumpAgonChat(
        tester,
        AgonTurn.answered,
        <ChatMessage>[
          writeAgonChatMessage(
            ChatAuthor.you,
            writeAgonNote(results, writtenOn: _device),
          ),
          writeAgonChatMessage(
            ChatAuthor.you,
            writeAgonNote(taskAnswer, writtenOn: _device),
          ),
        ],
      );
      await tester.tap(find.text(item.title));

      expect(openedItems.single.id, item.id);
      expect(find.text('Not in this workspace'), findsOneWidget);
      expect(find.text('problem $number'), findsOneWidget);
      expect(find.text('The agent of task $number answered.'), findsOneWidget);
      expect(find.textContaining('secret'), findsNothing);
    }
  });

  testWidgets('test_build_property_stopped_commands_are_one_line', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(90404);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final int stoppedCount = 1 + random.nextInt(_mostStoppedCommands);
      final AgonNote stopped = AgonResultsNote(
        List<AgonResult>.filled(
          stoppedCount,
          const AgonResult.withProblem(
            command: 'create_task',
            problem: stoppedByUserProblem,
          ),
        ),
      );

      await pumpAgonChat(tester, AgonTurn.answered, <ChatMessage>[
        writeAgonChatMessage(
          ChatAuthor.you,
          writeAgonNote(stopped, writtenOn: _device),
        ),
      ]);

      final Finder line = find.descendant(
        of: find.byType(AgonNoteView),
        matching: find.byType(Text),
      );
      final String words = tester.widget<Text>(line).data!;
      expect(words, startsWith('You stopped Agon. $stoppedCount thing'));
      expect(words, endsWith('not done.'));
    }
  });

  testWidgets('test_build_property_an_answer_that_looks_like_a_note_is_text', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(90405);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final String words = 'answer $i ${randomWordPhrase(random)}';
      final String note = writeAgonNote(
        TaskAnswerNote(taskTitle: 'task $i', answer: words),
        writtenOn: _device,
      );
      final String cutNote = note.substring(0, note.indexOf(words));
      final String answer = pickOne(random, <String>[note, '$cutNote$words']);

      await pumpAgonChat(tester, AgonTurn.answered, <ChatMessage>[
        writeAgonChatMessage(ChatAuthor.you, 'question $i'),
        writeAgonChatMessage(ChatAuthor.agent, answer),
        writeAgonChatMessage(ChatAuthor.you, '$cutNote$words'),
      ]);

      expect(tester.takeException(), isNull);
      expect(find.text('question $i'), findsOneWidget);
      expect(find.byType(AgonNoteView), findsNothing);
      expect(
        find.textContaining('answer $i', findRichText: true),
        findsWidgets,
      );
    }
  });

  testWidgets('test_leave_chat_property_brings_back_the_introduction', (
    WidgetTester tester,
  ) async {
    final ScriptedAgon agon = ScriptedAgon();
    final AppDependencies dependencies = agon.joinTo(
      buildGalleryDependencies(),
    );
    final AgonRepository repository = dependencies.agonRepository;
    final List<String> chosenIdeas = <String>[];
    await tester.pumpWidget(
      MaterialApp(
        theme: buildLightAppTheme(),
        home: Material(
          child: AgonChatView(
            dependencies: dependencies,
            onItemOpened: (AgonItem _) {},
            onIdeaChosen: chosenIdeas.add,
          ),
        ),
      ),
    );
    final Finder introduction = find.textContaining('Tell me what you want');
    final Finder ideas = find.byType(AppButton);
    final int ideaCount = ideas.evaluate().length;
    expect(ideaCount, greaterThan(0));

    for (int ideaIndex = 0; ideaIndex < ideaCount; ideaIndex += 1) {
      expect(introduction, findsOneWidget);
      final AppButton idea = tester.widget(ideas.at(ideaIndex));
      await tester.tap(ideas.at(ideaIndex));
      expect(chosenIdeas.last, idea.label);
      await repository.sendMessage('words $ideaIndex');
      await tester.pump();
      expect(introduction, findsNothing);
      repository.leaveChat();
      await tester.pump();
    }
  });
}
