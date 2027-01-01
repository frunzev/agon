import 'dart:math';

import 'package:agent_orchestration/features/tasks/run_task/conversation_view.dart';
import 'package:agent_orchestration/features/tasks/run_task/message_steps.dart';
import 'package:agent_orchestration/features/tasks/run_task/run_message_box.dart';
import 'package:agent_orchestration/shared/chat/composer_hint.dart';
import 'package:agent_orchestration/shared/chat/message_box_selects.dart';
import 'package:agent_orchestration/shared/data/app_dependencies.dart';
import 'package:agent_orchestration/shared/data/models/agent_catalog.dart';
import 'package:agent_orchestration/shared/data/models/agent_choice.dart';
import 'package:agent_orchestration/shared/data/models/agent_kind.dart';
import 'package:agent_orchestration/shared/data/models/run.dart';
import 'package:agent_orchestration/shared/data/rules/run_lifecycle.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:agent_orchestration/shared/presentation/message_box_notes.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/app_harness.dart';
import '../../../support/chat_composer_harness.dart';
import '../../../support/fakes.dart';
import '../../../support/gallery/gallery_agent_catalog.dart';
import '../../../support/gallery/gallery_identifiers.dart';
import '../../../support/message_box_menus.dart';
import '../../../support/random_inputs.dart';
import '../../../support/run_window_harness.dart';
import 'support/run_page_retry_harness.dart';
import 'support/task_run_screen_scenes.dart';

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

  testWidgets('test_send_property_the_message_names_the_agent_that_reads_'
      'it', (WidgetTester tester) async {
    final Random random = seededRandom(20270124);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final RunPageScene scene = randomRunPageScene(random);
      await tester.pumpWidget(const SizedBox.shrink());
      await openRunPage(
        tester,
        random: random,
        dependencies: scene.dependencies,
        runId: scene.run.id,
      );
      final ConversationView chat = tester.widget(
        find.byType(ConversationView),
      );
      final MessageReader reader = findMessageReader(
        run: scene.run,
        shownStep: chat.step,
        now: scene.dependencies.clock.now(),
      );

      await tester.enterText(findComposerField(), 'message $i');
      await tester.pump();
      await tapSendButton(tester);

      final ChatMessage sent = scene.dependencies.chatRepository
          .findConversation(scene.run.id)
          .messages
          .last;
      expect(sent.text, 'message $i');
      expect(sent.forStep, reader.name);
    }
  });

  testWidgets('test_stop_property_is_offered_until_the_run_ends', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(1700702);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final RunPageScene scene = randomRunPageScene(random);
      final Run run = scene.run;
      await tester.pumpWidget(const SizedBox.shrink());
      await openRunPage(
        tester,
        random: random,
        dependencies: scene.dependencies,
        runId: run.id,
      );

      final RunStep reader = findMessageStep(
        run: run,
        sentAt: scene.dependencies.clock.now(),
      );
      final TextField field = tester.widget(findComposerField());
      final bool isReaderAtWork =
          isRunActive(run) && reader.status == StepStatus.running;
      expect(
        find.byTooltip('Stop'),
        isRunActive(run) ? findsOneWidget : findsNothing,
      );
      expect(
        field.decoration!.hintText == describeWorkingAgentHint(reader.name),
        isReaderAtWork,
      );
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
