import 'dart:math';

import 'package:agent_orchestration/features/agents/talk_with_agon/agon_chat_view.dart';
import 'package:agent_orchestration/features/agents/talk_with_agon/agon_item_card.dart';
import 'package:agent_orchestration/features/agents/talk_with_agon/agon_item_lookup.dart';
import 'package:agent_orchestration/features/agents/talk_with_agon/agon_note.dart';
import 'package:agent_orchestration/shared/agon/agon_item.dart';
import 'package:agent_orchestration/shared/data/models/agon_chat.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/project.dart';
import 'package:agent_orchestration/shared/widgets/app_button.dart';
import 'package:agent_orchestration/shared/widgets/forms/composer_button.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/app_harness.dart';
import '../../../support/random_inputs.dart';
import 'support/desktop_windows.dart';

String _writeItemNote(AgonItem item) {
  return writeAgonNote(
    AgonResultsNote(<AgonResult>[
      AgonResult(command: 'open', item: item, reply: null, problem: null),
    ]),
    writtenOn: const DeviceId('this-computer'),
  );
}

void main() {
  testWidgets('test_agon_popup_property_an_idea_is_sent_once', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(6801);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final DesktopWindows windows = await openWindowsWithPopup(tester);
      final Finder ideas = find.descendant(
        of: find.descendant(
          of: windows.popup,
          matching: find.byType(AgonChatView),
        ),
        matching: find.byType(AppButton),
      );
      final int chosen = random.nextInt(ideas.evaluate().length);
      final AppButton idea = tester.widget<AppButton>(ideas.at(chosen));

      await tester.tap(ideas.at(chosen));
      await pumpFrames(tester);

      expect(windows.agon.receivedMessages, hasLength(1));
      expect(findInAgonChat(windows.popup, idea.label), findsOneWidget);
    }
  });

  testWidgets('test_agon_popup_property_stop_ends_the_turn', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(6802);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final DesktopWindows windows = await openWindowsWithPopup(tester);
      windows.agon.keepWorking();
      await windows.writeIn(
        windows.popup,
        'Please ${randomWordPhrase(random)}'.trim(),
      );

      await tester.tap(
        find.descendant(
          of: windows.popup,
          matching: find.byTooltip(stopAgentLabel),
        ),
      );
      await pumpFrames(tester);

      final AgonChat? chat = windows.dependencies.agonRepository.chat;
      expect(chat?.turn, AgonTurn.stopped);
    }
  });

  testWidgets('test_agon_popup_property_an_item_opens_in_the_full_app', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(6803);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final DesktopWindows windows = await openWindowsWithPopup(tester);
      final WorkspaceId workspaceId = windows.dependencies.workspaceRepository
          .currentWorkspace()
          .id;
      final Project project = pickOne(
        random,
        windows.dependencies.projectRepository.listProjects(workspaceId),
      );
      final AgonItem item = AgonItem(
        kind: AgonItemKind.project,
        id: project.id.value,
        title: project.name,
      );
      await windows.dependencies.agonRepository.sendMessage(
        _writeItemNote(item),
      );
      await windows.closeMainWindow();

      await tester.tap(
        find.descendant(
          of: windows.popup,
          matching: find.byType(AgonItemCard),
        ),
      );
      await pumpFrames(tester);

      expect(windows.mainWindow, findsOneWidget);
      expect(
        windows.navigation.currentRoute,
        findAgonItemPage(item: item, dependencies: windows.dependencies),
      );
    }
  });
}
