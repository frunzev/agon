import 'package:agent_orchestration/features/agents/talk_with_agon/agon_item_lookup.dart';
import 'package:agent_orchestration/features/agents/talk_with_agon/agon_message_box.dart';
import 'package:agent_orchestration/features/agents/talk_with_agon/agon_note.dart';
import 'package:agent_orchestration/shared/agon/agon_item.dart';
import 'package:agent_orchestration/shared/bridge/codecs/json_values.dart';
import 'package:agent_orchestration/shared/data/app_dependencies.dart';
import 'package:agent_orchestration/shared/navigation/app_navigation.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:agent_orchestration/shared/navigation/app_section.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../support/agon_item_arguments.dart';
import '../support/app_harness.dart';
import '../support/chat_composer_harness.dart';
import '../support/fakes.dart';
import '../support/scripted_agon.dart';
import 'gherkin/scenario_running.dart';

typedef MainAgentUiStep = StepDefinition<MainAgentUiWorld>;

const Duration _oneFrame = Duration(milliseconds: 100);
const int _mostFrames = 400;
const int _messagesPerAction = 2;

abstract interface class PageUiWorld {
  MainAgentUiWorld get app;
}

final class MainAgentUiWorld implements PageUiWorld {
  MainAgentUiWorld({required this.tester});

  final WidgetTester tester;
  final ScriptedAgon agon = ScriptedAgon();
  late AppDependencies dependencies = agon.joinTo(buildGalleryDependencies());
  Size windowSize = desktopSize;
  AppNavigation? _navigation;
  final Map<String, AgonItem> _items = <String, AgonItem>{};

  @override
  MainAgentUiWorld get app => this;

  AppNavigation get navigation => _navigation!;

  AgonItem findItem(String title) => _items[title]!;

  void rememberItem(String title, AgonItem item) {
    _items[title] = item;
  }

  Future<AgonItem> saveItem(AgonItemKind kind, String title) async {
    final AgonItem item = await saveAgonItem(
      kind: kind,
      title: title,
      dependencies: dependencies,
    );
    rememberItem(title, item);
    return item;
  }

  void replaceDependencies(AppDependencies next) {
    dependencies = agon.joinTo(next);
  }

  Future<void> openApp(AppRoute route) async {
    await tester.pumpWidget(const SizedBox.shrink());
    _navigation = await pumpApp(
      tester,
      size: windowSize,
      route: route,
      dependencies: dependencies,
    );
  }

  Future<void> openAppIfClosed() async {
    if (_navigation == null) {
      await openApp(const SectionRoute(AppSection.tasks));
    }
  }

  Future<void> openItem(AgonItem item) async {
    await openAppIfClosed();
    openAgonItem(
      item: item,
      dependencies: dependencies,
      navigation: navigation,
    );
    await pumpFrames(tester);
  }

  Future<void> openAgon() async {
    await openAppIfClosed();
    if (!navigation.isAgonOpen) {
      navigation.openAgon();
      await pumpFrames(tester);
    }
  }

  Future<void> writeToAgon(String message) async {
    await openAppIfClosed();
    await writeInFrame(find.byType(AgonMessageBox), message);
  }

  Future<void> writeInFrame(Finder frame, String message) async {
    final Finder field = find.descendant(
      of: frame,
      matching: findComposerField(),
    );
    await tester.enterText(field, message);
    await tester.pump();
    await tester.tap(find.descendant(of: frame, matching: findSendButton()));
    await tester.pump();
  }

  void answerWithActions(List<JsonObject> actions) {
    agon.answerNext(writeAgonReply('Doing it now.', actions));
  }

  Future<void> letAgonAct(JsonObject action) async {
    final int earlierMessages = agon.receivedMessages.length;
    answerWithActions(<JsonObject>[action]);
    await writeToAgon('take care of it');
    await pumpUntil(
      () =>
          agon.receivedMessages.length == earlierMessages + _messagesPerAction,
      awaited: 'the result of what Agon did',
    );
    await letAgonFinish();
  }

  AgonResult readLastResult() {
    final String lastMessage = agon.receivedMessages.last;
    final AgonNote? note = readAgonNote(lastMessage);
    if (note is! AgonResultsNote) {
      throw StateError('Agon got no result: $lastMessage');
    }
    return note.results.single;
  }

  Future<void> pumpUntil(
    ValueGetter<bool> isReached, {
    required String awaited,
  }) async {
    for (int frame = 0; frame < _mostFrames; frame += 1) {
      if (isReached()) {
        return;
      }
      await tester.pump(_oneFrame);
    }
    fail('The app never came to this: $awaited');
  }

  Future<void> letAgonFinish() async {
    await pumpUntil(
      () =>
          dependencies.agonRepository.chat?.answers.last == finishedAgonAnswer,
      awaited: 'Agon has nothing left to do',
    );
    await pumpFrames(tester);
  }
}
