import 'dart:math';

import 'package:agent_orchestration/data/app_dependencies.dart';
import 'package:agent_orchestration/data/fakes.dart';
import 'package:agent_orchestration/data/gallery/gallery_agent_catalog.dart';
import 'package:agent_orchestration/data/gallery/gallery_identifiers.dart';
import 'package:agent_orchestration/data/models/agent_catalog.dart';
import 'package:agent_orchestration/data/models/agent_choice.dart';
import 'package:agent_orchestration/data/models/agent_kind.dart';
import 'package:agent_orchestration/data/models/run.dart';
import 'package:agent_orchestration/data/rules/run_lifecycle.dart';
import 'package:agent_orchestration/presentation/message_box_notes.dart';
import 'package:agent_orchestration/screens/chat/message_box_selects.dart';
import 'package:agent_orchestration/screens/task_run/message_steps.dart';
import 'package:agent_orchestration/screens/task_run/run_message_box.dart';
import 'package:agent_orchestration/shell/app_route.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../support/app_harness.dart';
import '../../support/chat_composer_harness.dart';
import '../../support/message_box_menus.dart';
import '../../support/random_inputs.dart';
import '../../support/run_window_harness.dart';

const TaskRunRoute _runRoute = TaskRunRoute(GalleryRunIds.release42);
final Finder _box = find.byType(RunMessageBox);

Future<AppDependencies> _openRun(WidgetTester tester) async {
  final AppDependencies dependencies = removeApprovals(
    buildGalleryDependencies(),
  );
  await tester.pumpWidget(const SizedBox.shrink());
  await pumpApp(
    tester,
    size: desktopSize,
    route: _runRoute,
    dependencies: dependencies,
  );
  return dependencies;
}

void main() {
  testWidgets('test_send_property_only_a_changed_choice_goes_along', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(1700701);
    final AgentOffer offer = galleryAgentCatalog.findOffer(
      AgentKind.claudeCode,
    )!;

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final AppDependencies dependencies = await _openRun(tester);
      final AgentModel? model = random.nextBool()
          ? pickOne(random, offer.models)
          : null;
      if (model != null) {
        await chooseInBox(
          tester,
          box: _box,
          menuLabel: modelMenuLabel,
          optionLabel: model.name,
        );
      }

      await tester.enterText(findComposerField(), 'message $i');
      await tester.pump();
      await tapSendButton(tester);

      final ChatMessage sent = dependencies.chatRepository
          .findConversation(GalleryRunIds.release42)
          .messages
          .last;
      final AgentChoice? sentChoice = sent.choice;
      expect(sent.text, 'message $i');
      expect(sentChoice?.model, model?.identifier);
    }
  });

  testWidgets('test_notes_property_name_the_reader_when_another_shows', (
    WidgetTester tester,
  ) async {
    final AppDependencies dependencies = await _openRun(tester);
    final Run run = dependencies.taskRepository.findRun(
      GalleryRunIds.release42,
    );
    final RunStep reader = findMessageStep(
      run: run,
      sentAt: dependencies.clock.now(),
    );
    final Finder note = find.text(describeMessageReader(reader.name));

    for (final RunStep step in run.steps) {
      await chooseInBox(
        tester,
        box: _box,
        menuLabel: stepMenuLabel,
        optionLabel: step.name,
      );

      expect(note, step.name == reader.name ? findsNothing : findsOneWidget);
    }
  });

  testWidgets('test_stop_property_ends_the_run_and_leaves_the_box', (
    WidgetTester tester,
  ) async {
    final AppDependencies dependencies = await _openRun(tester);

    await tester.tap(find.byTooltip('Stop'));
    await pumpFrames(tester);

    final Run stopped = dependencies.taskRepository.findRun(
      GalleryRunIds.release42,
    );
    expect(isRunActive(stopped), isFalse);
    expect(find.byTooltip('Stop'), findsNothing);
    expect(findSendButton(), findsOneWidget);
  });
}
