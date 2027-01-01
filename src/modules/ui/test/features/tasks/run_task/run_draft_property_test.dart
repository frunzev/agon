import 'dart:math';

import 'package:agent_orchestration/features/tasks/run_task/run_message_box.dart';
import 'package:agent_orchestration/shared/chat/file_chips.dart';
import 'package:agent_orchestration/shared/chat/message_box_selects.dart';
import 'package:agent_orchestration/shared/chat/message_files.dart';
import 'package:agent_orchestration/shared/data/app_dependencies.dart';
import 'package:agent_orchestration/shared/data/models/agent_catalog.dart';
import 'package:agent_orchestration/shared/data/models/agent_kind.dart';
import 'package:agent_orchestration/shared/data/models/run.dart';
import 'package:agent_orchestration/shared/navigation/app_navigation.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:agent_orchestration/shared/navigation/app_section.dart';
import 'package:file_selector_platform_interface/file_selector_platform_interface.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/app_harness.dart';
import '../../../support/attached_file_samples.dart';
import '../../../support/chat_composer_harness.dart';
import '../../../support/fakes.dart';
import '../../../support/gallery/gallery_agent_catalog.dart';
import '../../../support/gallery/gallery_identifiers.dart';
import '../../../support/message_box_menus.dart';
import '../../../support/random_inputs.dart';
import '../../../support/recording_native_windows.dart';
import '../../../support/run_window_harness.dart';

const TaskRunRoute _runRoute = TaskRunRoute(GalleryRunIds.release42);

final Finder _chips = find.descendant(
  of: find.byType(RunMessageBox),
  matching: find.byType(FileChips),
);

Future<AppNavigation> _openRun(
  WidgetTester tester,
  AppDependencies dependencies, {
  required bool isOwnWindow,
}) {
  if (isOwnWindow) {
    return pumpRunWindow(
      tester,
      runId: _runRoute.runId,
      dependencies: dependencies,
      onTopSwitch: RecordingOnTopSwitch(),
    );
  }
  return pumpApp(
    tester,
    size: desktopSize,
    route: _runRoute,
    dependencies: dependencies,
  );
}

void main() {
  testWidgets('test_run_draft_property_a_started_message_waits_elsewhere', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(1700711);
    final List<AgentModel> models = galleryAgentCatalog
        .findOffer(AgentKind.claudeCode)!
        .models;

    for (int i = 0; i < widgetPropertyIterations * 2; i += 1) {
      final AppDependencies dependencies = removeApprovals(
        buildGalleryDependencies(),
      );
      final bool isOwnWindow = random.nextBool();
      final AppNavigation navigation = await _openRun(
        tester,
        dependencies,
        isOwnWindow: isOwnWindow,
      );
      final String typed = 'message $i ${randomWordPhrase(random)}'.trim();
      final AgentModel model = pickOne(random, models);
      final bool hasFile = random.nextBool();
      await chooseInBox(
        tester,
        box: find.byType(RunMessageBox),
        menuLabel: modelMenuLabel,
        optionLabel: model.name,
      );
      if (hasFile) {
        FileSelectorPlatform.instance = ScriptedFileSelector(<String>[
          '/files/plan-$i.txt',
        ]);
        await tester.tap(find.byTooltip(addFileLabel).last);
        await pumpFrames(tester);
      }
      await tester.enterText(findComposerField().last, typed);
      await tester.pump();

      if (isOwnWindow || random.nextBool()) {
        await tester.tap(find.byTooltip('Open files'));
        await pumpFrames(tester);
        expect(navigation.currentRoute, isA<ProjectFilesRoute>());
        navigation.closeRoute();
      } else {
        navigation.openSection(const SectionRoute(AppSection.tasks));
        await pumpFrames(tester);
        navigation.openRoute(_runRoute);
      }
      await pumpFrames(tester);

      expect(find.text(typed), findsOneWidget);
      expect(find.byType(FileChips), hasFile ? findsOneWidget : findsNothing);
      await tapSendButton(tester);
      final ChatMessage sent = dependencies.chatRepository
          .findConversation(_runRoute.runId)
          .messages
          .last;
      expect(sent.text, startsWith(typed));
      expect(sent.text.contains('plan-$i.txt'), hasFile);
      expect(sent.choice?.model, model.identifier);
      expect(_chips, findsNothing);
    }
  });
}
