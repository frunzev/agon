import 'package:agent_orchestration/features/agents/talk_with_agon/agon_chat_view.dart';
import 'package:agent_orchestration/features/agents/talk_with_agon/agon_message_box.dart';
import 'package:agent_orchestration/features/agents/talk_with_agon/agon_shown_page.dart';
import 'package:agent_orchestration/shared/widgets/app_button.dart';
import 'package:flutter_test/flutter_test.dart';

import '../support/app_harness.dart';
import '../support/scripted_agon.dart';
import 'gherkin/feature_model.dart';
import 'gherkin/step_pattern.dart';
import 'main_agent_ui_world.dart';

const String _answerHint = 'Or write your answer';

Finder _findAnswers() {
  return find.descendant(
    of: find.byType(AgonChatView),
    matching: find.byType(AppButton),
  );
}

Finder _findAnswer(String answer) {
  return find.descendant(of: _findAnswers(), matching: find.text(answer));
}

Finder _findAnswerHint() {
  return find.descendant(
    of: find.byType(AgonMessageBox),
    matching: find.text(_answerHint),
  );
}

Future<void> _askWithAnswers(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final String question = captures.texts.first;
  final List<String> answers = captures.texts.sublist(1);
  world.agon.answerNext(writeAgonQuestion(question, answers));
  await world.writeToAgon('make a task');
  await pumpFrames(world.tester);

  expect(find.text(question), findsOneWidget);
  expect(_findAnswers(), findsNWidgets(answers.length));
  for (final String answer in answers) {
    expect(_findAnswer(answer), findsOneWidget);
  }
  expect(_findAnswerHint(), findsOneWidget);
}

Future<void> _pickAnswer(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  await world.tester.tap(_findAnswer(captures.texts.single));
  await pumpFrames(world.tester);
}

Future<void> _checkAgonReads(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(
    readUserWords(world.agon.receivedMessages.last),
    captures.texts.single,
  );
}

Future<void> _checkNoAnswers(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  await world.letAgonFinish();
  expect(_findAnswers(), findsNothing);
  expect(_findAnswerHint(), findsNothing);
}

List<MainAgentUiStep> listMainAgentAnswerSteps() {
  return const <MainAgentUiStep>[
    MainAgentUiStep(
      pattern: 'Agon asked {string} and offered {string} and {string}',
      handler: _askWithAnswers,
    ),
    MainAgentUiStep(
      pattern: 'the user picks the answer {string}',
      handler: _pickAnswer,
    ),
    MainAgentUiStep(
      pattern: 'Agon reads the message {string}',
      handler: _checkAgonReads,
    ),
    MainAgentUiStep(
      pattern: 'the chat offers no answers any more',
      handler: _checkNoAnswers,
    ),
  ];
}
