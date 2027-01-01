import 'dart:async';

import 'package:agent_orchestration/features/agents/talk_with_agon/agon_message_box.dart';
import 'package:agent_orchestration/shared/chat/file_chips.dart';
import 'package:agent_orchestration/shared/chat/message_files.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:agent_orchestration/shared/navigation/app_section.dart';
import 'package:file_selector_platform_interface/file_selector_platform_interface.dart';
import 'package:flutter_test/flutter_test.dart';

import '../support/app_harness.dart';
import '../support/attached_file_samples.dart';
import '../support/chat_composer_harness.dart';
import '../support/fakes.dart';
import 'gherkin/feature_model.dart';
import 'gherkin/step_pattern.dart';
import 'main_agent_ui_world.dart';

const String silentServerProblem = 'the app server does not answer';
const AppRoute pageWithoutTryAgain = SectionRoute(AppSection.rules);

const List<MainAgentUiStep> mainAgentUnsentSteps = <MainAgentUiStep>[
  MainAgentUiStep(
    pattern: 'the app server does not answer',
    handler: _silenceAppServer,
  ),
  MainAgentUiStep(
    pattern: 'the app server answers again',
    handler: _reachAppServer,
  ),
  MainAgentUiStep(
    pattern: 'the message box of Agon is empty',
    handler: _checkEmptyBox,
  ),
  MainAgentUiStep(
    pattern: 'the app server takes its time to answer',
    handler: _slowAppServer,
  ),
  MainAgentUiStep(
    pattern: 'the user goes on with {string} before the message is sent',
    handler: _writeOn,
  ),
  MainAgentUiStep(pattern: 'the message is sent', handler: _finishSending),
  MainAgentUiStep(
    pattern:
        'the user wrote {string} to Agon on a phone and added the file '
        '{string}',
    handler: _writeOnPhone,
  ),
  MainAgentUiStep(
    pattern: 'the app server takes its time to answer a phone',
    handler: _slowAppServerOfPhone,
  ),
  MainAgentUiStep(pattern: 'the user turns the phone', handler: _turnPhone),
  MainAgentUiStep(
    pattern: 'the message box of Agon holds the file {string}',
    handler: _checkFileInBox,
  ),
];

Future<void> _silenceAppServer(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  world.agon.sendingProblem = silentServerProblem;
  await world.openApp(pageWithoutTryAgain);
}

Future<void> _reachAppServer(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  world.agon.sendingProblem = null;
}

Future<void> _checkEmptyBox(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(world.navigation.agonMessage.text, isEmpty);
}

Future<void> _slowAppServer(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  _findChat(world).slowSend = Completer<void>();
  await world.openApp(pageWithoutTryAgain);
}

Future<void> _slowAppServerOfPhone(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  world.windowSize = phoneSize;
  await _slowAppServer(world, captures, table);
}

Future<void> _writeOnPhone(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final [String message, String fileName] = captures.texts;
  world.windowSize = phoneSize;
  await world.openApp(pageWithoutTryAgain);
  FileSelectorPlatform.instance = ScriptedFileSelector(<String>[
    '/files/$fileName',
  ]);
  await world.tester.enterText(_findAgonField(), message);
  await world.tester.pump();
  await world.tester.tap(find.byTooltip(addFileLabel));
  await pumpFrames(world.tester);
}

Future<void> _turnPhone(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  world.tester.view.physicalSize = phoneSize.flipped;
  await pumpFrames(world.tester);
}

Future<void> _checkFileInBox(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final Finder chips = find.descendant(
    of: find.byType(AgonMessageBox),
    matching: find.byType(FileChips),
  );
  expect(
    find.descendant(of: chips, matching: find.text(captures.texts.single)),
    findsOneWidget,
  );
}

Finder _findAgonField() {
  return find.descendant(
    of: find.byType(AgonMessageBox),
    matching: findComposerField(),
  );
}

Future<void> _writeOn(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final String writtenText = world.navigation.agonMessage.text;
  await world.tester.enterText(
    _findAgonField(),
    '$writtenText ${captures.texts.single}',
  );
  await world.tester.pump();
  expect(_findChat(world).chat, isNull);
}

Future<void> _finishSending(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final FakeAgonRepository chat = _findChat(world);
  chat.slowSend!.complete();
  await world.pumpUntil(() => chat.chat != null, awaited: 'the sent message');
  await pumpFrames(world.tester);
}

FakeAgonRepository _findChat(MainAgentUiWorld world) {
  return world.dependencies.agonRepository as FakeAgonRepository;
}
