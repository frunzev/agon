import 'dart:math';

import 'package:agent_orchestration/features/tasks/run_task/run_message_box.dart';
import 'package:agent_orchestration/shared/chat/decision_card.dart';
import 'package:agent_orchestration/shared/data/models/approval.dart';
import 'package:agent_orchestration/shared/data/models/person_step.dart';
import 'package:agent_orchestration/shared/data/models/run.dart';
import 'package:agent_orchestration/shared/data/rules/run_lifecycle.dart';
import 'package:agent_orchestration/shared/presentation/message_box_notes.dart';
import 'package:agent_orchestration/shared/presentation/run_text.dart';
import 'package:agent_orchestration/shared/widgets/app_button.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/chat_composer_harness.dart';
import '../../../support/gallery/gallery_moments.dart';
import '../../../support/person_step_dependencies.dart';
import '../../../support/random_branching_workflows.dart';
import '../../../support/random_inputs.dart';
import 'support/run_page_retry_harness.dart';
import 'support/task_run_screen_scenes.dart';

const int _longestWaitMinutes = 300;

OpenPersonStep _askAbout(Random random, Run run, RunStep step, int index) {
  final bool hasAskedTime = random.nextInt(4) != 0;
  final Duration waited = Duration(
    minutes: random.nextInt(_longestWaitMinutes),
  );
  return OpenPersonStep(
    runId: run.id,
    stepName: step.name,
    question: 'Question $index: ${randomWordPhrase(random)}?',
    choices: <String>[
      for (final String outcome in sampleOutcomes)
        if (random.nextBool()) outcome,
    ],
    askedAt: hasAskedTime ? galleryNow.subtract(waited) : null,
  );
}

List<OpenPersonStep> _randomQuestions(Random random, Run run) {
  final List<RunStep> asked = <RunStep>[
    for (final RunStep step in run.steps)
      if (random.nextBool()) step,
  ];
  return <OpenPersonStep>[
    for (int index = 0; index < asked.length; index += 1)
      _askAbout(random, run, asked[index], index),
  ];
}

typedef _QuestionScene = ({RunPageScene scene, List<OpenPersonStep> own});

_QuestionScene _randomQuestionScene(Random random) {
  final Run run = randomRunOfTask(
    random,
    task: pickOne(random, listGalleryWork()),
  );
  final List<OpenPersonStep> own = _randomQuestions(random, run);
  final RunPageScene scene = buildRunPageScene(
    run: run,
    openSteps: <OpenPersonStep>[galleryOpenQuestion, ...own],
    approvals: const <ApprovalRequest>[],
  );
  return (scene: scene, own: own);
}

Future<void> _openScene(
  WidgetTester tester,
  Random random,
  RunPageScene scene,
) async {
  await tester.pumpWidget(const SizedBox.shrink());
  await openRunPage(
    tester,
    random: random,
    dependencies: scene.dependencies,
    runId: scene.run.id,
  );
}

Future<_QuestionScene> _openQuestionPage(
  WidgetTester tester,
  Random random,
) async {
  final _QuestionScene question = _randomQuestionScene(random);
  await _openScene(tester, random, question.scene);
  return question;
}

List<OpenPersonStep> _listExpectedQuestions(_QuestionScene question) {
  if (!isRunActive(question.scene.run)) {
    return const <OpenPersonStep>[];
  }
  return question.own;
}

RunPageScene _randomAskedSceneWithSteps(Random random) {
  _QuestionScene question = _randomQuestionScene(random);
  while (_listExpectedQuestions(question).isEmpty ||
      question.scene.run.steps.length == 1) {
    question = _randomQuestionScene(random);
  }
  return question.scene;
}

List<OpenPersonStep> _listOpenQuestions(_QuestionScene question) {
  return <OpenPersonStep>[
    for (final OpenPersonStep asked
        in question.scene.dependencies.personStepRepository
            .listOpenPersonSteps())
      if (asked.runId == question.scene.run.id) asked,
  ];
}

Future<({_QuestionScene question, List<OpenPersonStep> asked})>
_openAskedQuestions(WidgetTester tester, Random random) async {
  final _QuestionScene question = await _openQuestionPage(tester, random);
  return (question: question, asked: _listOpenQuestions(question));
}

Future<void> _writeAnswer(WidgetTester tester, String answer) async {
  await tester.enterText(findComposerField(), answer);
  await tester.pump();
  await tapSendButton(tester);
}

void main() {
  testWidgets(
    'test_task_run_screen_answer_property_no_step_reads_it_as_a_message',
    (WidgetTester tester) async {
      final Random random = seededRandom(115706);
      for (int i = 0; i < widgetPropertyIterations; i += 1) {
        final RunPageScene scene = _randomAskedSceneWithSteps(random);
        await _openScene(tester, random, scene);

        for (final RunStep shownStep in scene.run.steps) {
          final RunMessageBox box = tester.widget(find.byType(RunMessageBox));
          box.onStepChosen(shownStep.name);
          await tester.pump();

          for (final RunStep step in scene.run.steps) {
            expect(find.text(describeMessageReader(step.name)), findsNothing);
          }
        }
      }
    },
  );

  testWidgets(
    'test_task_run_screen_build_decisions_property_asks_every_question',
    (WidgetTester tester) async {
      final Random random = seededRandom(115701);
      for (int i = 0; i < widgetPropertyIterations; i += 1) {
        final _QuestionScene question = await _openQuestionPage(
          tester,
          random,
        );
        final List<String> shownTitles = <String>[
          for (final DecisionCard card in tester.widgetList<DecisionCard>(
            find.byType(DecisionCard),
          ))
            card.title,
        ];

        expect(shownTitles, <String>[
          for (final OpenPersonStep asked in _listExpectedQuestions(question))
            asked.question,
        ]);
        expect(find.text(questionText), findsNothing);
        expect(tester.takeException(), isNull);
      }
    },
  );

  testWidgets(
    'test_task_run_screen_build_decisions_property_offers_every_choice',
    (WidgetTester tester) async {
      final Random random = seededRandom(115702);
      for (int i = 0; i < widgetPropertyIterations * 2; i += 1) {
        final _QuestionScene question = await _openQuestionPage(
          tester,
          random,
        );
        final List<String> shownChoices = <String>[
          for (final AppButton button in tester.widgetList<AppButton>(
            find.descendant(
              of: find.byType(DecisionCard),
              matching: find.byType(AppButton),
            ),
          ))
            button.label,
        ];
        expect(shownChoices, <String>[
          for (final OpenPersonStep asked in _listExpectedQuestions(question))
            ...asked.choices.map(capitalizeFirstLetter),
        ]);
      }
    },
  );

  testWidgets(
    'test_task_run_screen_build_decisions_property_card_sits_above_the_box',
    (WidgetTester tester) async {
      final Random random = seededRandom(115703);
      for (int i = 0; i < widgetPropertyIterations; i += 1) {
        final _QuestionScene question = await _openQuestionPage(
          tester,
          random,
        );
        if (_listExpectedQuestions(question).isEmpty) {
          continue;
        }

        final Rect card = tester.getRect(find.byType(DecisionCard).last);
        final Rect box = tester.getRect(find.byType(RunMessageBox));
        expect(card.bottom, lessThanOrEqualTo(box.top));
      }
    },
  );

  testWidgets(
    'test_task_run_screen_answer_property_message_answers_first_question',
    (WidgetTester tester) async {
      final Random random = seededRandom(115704);
      for (int i = 0; i < widgetPropertyIterations * 2; i += 1) {
        final (:_QuestionScene question, :List<OpenPersonStep> asked) =
            await _openAskedQuestions(tester, random);
        if (asked.isEmpty) {
          continue;
        }
        final List<String> choices = asked.first.choices;
        final String answer = choices.isEmpty
            ? 'answer $i'
            : pickOne(random, choices);

        await _writeAnswer(tester, answer);

        expect(_listOpenQuestions(question), asked.sublist(1));
        expect(readComposerInput(tester).controller.text, isEmpty);
        expect(tester.takeException(), isNull);
      }
    },
  );

  testWidgets(
    'test_task_run_screen_answer_property_refused_answer_stays_written',
    (WidgetTester tester) async {
      final Random random = seededRandom(115705);
      for (int i = 0; i < widgetPropertyIterations * 2; i += 1) {
        final (:_QuestionScene question, :List<OpenPersonStep> asked) =
            await _openAskedQuestions(tester, random);
        if (asked.isEmpty || asked.first.choices.isEmpty) {
          continue;
        }
        final String answer = 'none of these $i';

        await _writeAnswer(tester, answer);

        expect(_listOpenQuestions(question), asked);
        expect(readComposerInput(tester).controller.text, answer);
        expect(tester.takeException(), isNull);
      }
    },
  );
}
