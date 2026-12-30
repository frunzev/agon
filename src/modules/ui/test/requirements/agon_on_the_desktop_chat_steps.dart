import 'package:agent_orchestration/features/agents/talk_with_agon/agon_message_box.dart';
import 'package:agent_orchestration/features/agents/talk_with_agon/agon_popup_screen.dart';
import 'package:agent_orchestration/features/agents/talk_with_agon/desktop_question_card.dart';
import 'package:agent_orchestration/shared/chat/message_box_selects.dart';
import 'package:agent_orchestration/shared/data/models/agent_choice.dart';
import 'package:agent_orchestration/shared/data/models/agon_chat.dart';
import 'package:flutter_test/flutter_test.dart';

import '../features/agents/talk_with_agon/support/desktop_windows.dart';
import '../support/message_box_menus.dart';
import '../support/scripted_agon.dart';
import 'agon_on_the_desktop_ui_world.dart';
import 'gherkin/feature_model.dart';
import 'gherkin/step_pattern.dart';

const String _olderMessage = 'what can you do?';
const String _closePopupLabel = 'Close';

List<AgonOnTheDesktopStep> listDesktopChatSteps() {
  return <AgonOnTheDesktopStep>[
    const AgonOnTheDesktopStep(
      pattern: 'the user clicks the round Agon button',
      handler: _pressRoundButton,
    ),
    const AgonOnTheDesktopStep(
      pattern: 'a popup chat with Agon opens on top of Chrome',
      handler: _checkPopupOnTop,
    ),
    const AgonOnTheDesktopStep(
      pattern: 'the user can write to Agon in it',
      handler: _checkWritingInPopup,
    ),
    const AgonOnTheDesktopStep(
      pattern: "the user chose {string} in Agon's message box",
      handler: _chooseAgent,
    ),
    const AgonOnTheDesktopStep(
      pattern: 'the user tells Agon {string} in the popup chat',
      handler: _writeInPopup,
    ),
    const AgonOnTheDesktopStep(
      pattern: '{string} does the work',
      handler: _checkWorkingAgent,
    ),
    const AgonOnTheDesktopStep(
      pattern: 'the popup chat shows what Agon wants to do',
      handler: _checkQuestionInPopup,
    ),
    const AgonOnTheDesktopStep(
      pattern: 'it offers {string} and {string}',
      handler: _checkAnswersInPopup,
    ),
    const AgonOnTheDesktopStep(
      pattern: 'the popup chat with Agon is open',
      handler: _openPopup,
    ),
    for (final String verb in <String>['wrote', 'writes'])
      AgonOnTheDesktopStep(
        pattern: 'the user $verb {string} in the popup chat',
        handler: _writeInPopup,
      ),
    const AgonOnTheDesktopStep(
      pattern: 'the user wrote {string} to Agon in the popup chat',
      handler: _writeAfterOlderMessage,
    ),
    const AgonOnTheDesktopStep(
      pattern: 'the user wrote {string} to Agon in the full app',
      handler: _writeInFullApp,
    ),
    const AgonOnTheDesktopStep(
      pattern: 'the user opens the full app',
      handler: _openFullApp,
    ),
    const AgonOnTheDesktopStep(
      pattern: 'its chat with Agon shows {string} and every older message',
      handler: _checkHistoryInFullApp,
    ),
    const AgonOnTheDesktopStep(
      pattern: "the popup chat shows {string} and Agon's answer",
      handler: _checkMessageAndAnswerInPopup,
    ),
    const AgonOnTheDesktopStep(
      pattern: 'the user closes the popup chat',
      handler: _closePopup,
    ),
    const AgonOnTheDesktopStep(
      pattern: 'no popup chat is on the screen',
      handler: _checkNoPopup,
    ),
    const AgonOnTheDesktopStep(
      pattern: 'the popup chat and the full app are both open',
      handler: _openPopup,
    ),
    const AgonOnTheDesktopStep(
      pattern: 'the full app shows {string} too',
      handler: _checkMessageInFullApp,
    ),
  ];
}

Finder _findQuestionIn(Finder window) {
  return find.descendant(
    of: window,
    matching: find.byType(DesktopQuestionCard),
  );
}

Future<void> _pressRoundButton(
  AgonOnTheDesktopWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  await world.openAllowed();
  world.windows.surface.pressRoundButton();
  await world.windows.settle();
}

Future<void> _checkPopupOnTop(
  AgonOnTheDesktopWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(world.windows.popup, findsOneWidget);
  expect(world.windows.nativeWindows.opened.last.isPopup, isTrue);
}

Future<void> _checkWritingInPopup(
  AgonOnTheDesktopWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  const String message = 'find flights';
  await world.writeInPopup(message);
  expect(findInAgonChat(world.windows.popup, message), findsOneWidget);
}

Future<void> _chooseAgent(
  AgonOnTheDesktopWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  await world.openAllowed();
  await chooseInBox(
    world.tester,
    box: find.descendant(
      of: world.windows.mainWindow,
      matching: find.byType(AgonMessageBox),
    ),
    menuLabel: agentMenuLabel,
    optionLabel: captures.texts.single,
  );
}

Future<void> _writeInPopup(
  AgonOnTheDesktopWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  await world.writeInPopup(captures.texts.single);
}

Future<void> _checkWorkingAgent(
  AgonOnTheDesktopWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final AgonChat chat = world.windows.dependencies.agonRepository.chat!;
  final AgentChoice choice = chat.choice!;
  expect(choice.agent.label, captures.texts.single);
}

Future<void> _checkQuestionInPopup(
  AgonOnTheDesktopWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final DesktopQuestionCard card = world.tester.widget<DesktopQuestionCard>(
    _findQuestionIn(world.windows.popup),
  );
  expect(card.question, world.rig.control.openQuestion);
  expect(card.question.title, isNotEmpty);
  expect(
    find.descendant(
      of: _findQuestionIn(world.windows.popup),
      matching: find.text(card.question.title),
    ),
    findsOneWidget,
  );
}

Future<void> _checkAnswersInPopup(
  AgonOnTheDesktopWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  for (final String answer in captures.texts) {
    expect(
      find.descendant(
        of: _findQuestionIn(world.windows.popup),
        matching: find.text(answer),
      ),
      findsOneWidget,
    );
  }
}

Future<void> _openPopup(
  AgonOnTheDesktopWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  await world.openPopup();
}

Future<void> _closePopup(
  AgonOnTheDesktopWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final Finder closeButton = find.descendant(
    of: world.windows.popup,
    matching: find.byTooltip(_closePopupLabel),
  );

  await world.tester.tap(closeButton);
  await world.windows.settle();
}

Future<void> _checkNoPopup(
  AgonOnTheDesktopWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(world.windows.popup, findsNothing);
}

Future<void> _writeAfterOlderMessage(
  AgonOnTheDesktopWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  await world.writeInPopup(_olderMessage);
  await world.writeInPopup(captures.texts.single);
}

Future<void> _writeInFullApp(
  AgonOnTheDesktopWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  await world.openAllowed();
  await world.windows.writeIn(world.windows.mainWindow, captures.texts.single);
}

Future<void> _openFullApp(
  AgonOnTheDesktopWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  await world.windows.closeMainWindow();
  await world.tester.tap(find.byTooltip(openFullAppLabel));
  await world.windows.settle();
}

Future<void> _checkHistoryInFullApp(
  AgonOnTheDesktopWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final Finder fullApp = world.windows.mainWindow;
  expect(findInAgonChat(fullApp, captures.texts.single), findsOneWidget);
  expect(findInAgonChat(fullApp, _olderMessage), findsOneWidget);
}

Future<void> _checkMessageAndAnswerInPopup(
  AgonOnTheDesktopWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final Finder popup = world.windows.popup;
  expect(findInAgonChat(popup, captures.texts.single), findsOneWidget);
  expect(findInAgonChat(popup, finishedAgonAnswer), findsOneWidget);
}

Future<void> _checkMessageInFullApp(
  AgonOnTheDesktopWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(
    findInAgonChat(world.windows.mainWindow, captures.texts.single),
    findsOneWidget,
  );
}
