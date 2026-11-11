import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/data/app_dependencies.dart';
import 'package:agent_orchestration/data/fakes.dart';
import 'package:agent_orchestration/data/gallery/gallery_identifiers.dart';
import 'package:agent_orchestration/data/gallery/gallery_run_logs.dart';
import 'package:agent_orchestration/data/models/run.dart';
import 'package:agent_orchestration/screens/chat/conversation_view.dart';
import 'package:agent_orchestration/screens/task_run/step_conversation_entries.dart';
import 'package:agent_orchestration/shell/app_navigation.dart';
import 'package:agent_orchestration/shell/app_route.dart';
import 'package:agent_orchestration/widgets/route_line.dart';

import '../support/app_harness.dart';

const String _newestBuildSpeech =
    "The build passes now. Pushing needs your approval, so I'm asking for it.";
const String _personMessage = 'Do that, then push to the release branch.';
const String _planSpeech =
    'The release needs a signed iOS archive first, then the model training '
    'run on a GPU runner.';

List<StepConversationEntry> _readShownEntries(WidgetTester tester) {
  return tester
      .widget<ConversationView>(find.byType(ConversationView))
      .entries;
}

void _expectBuildConversation(WidgetTester tester) {
  final List<StepConversationEntry> entries = _readShownEntries(tester);
  final List<ToolCallEntry> calls = <ToolCallEntry>[
    for (final StepConversationEntry entry in entries)
      if (entry is ToolCallEntry) entry,
  ];
  final List<String> messages = <String>[
    for (final StepConversationEntry entry in entries)
      if (entry is PersonMessageEntry) entry.message.text,
  ];

  expect(find.text(_newestBuildSpeech), findsOneWidget);
  expect(calls, hasLength(3));
  for (final ToolCallEntry call in calls) {
    expect(call.answer, isNotNull);
  }
  expect(calls[0].answer!.line.isError, isTrue);
  expect(calls[1].call.fileChanges.single.path, galleryReleaseLanePath);
  expect(messages, <String>[_personMessage]);
  expect(entries.first, isA<PlainLogEntry>());
}

void expectRunningRun(WidgetTester tester) {
  expect(find.text('release #42'), findsOneWidget);
  expect(
    find.text('Ship release 2.4 · acme-app · started 4 min ago'),
    findsOneWidget,
  );
  expect(find.text('Cancel run'), findsOneWidget);
  expect(find.text('Chat with agent'), findsNothing);
  expect(find.text('Steps'), findsOneWidget);
  expect(find.text('plan'), findsOneWidget);
  expect(find.text('office-server · 2 min 10 s'), findsOneWidget);
  expect(find.text('mac-studio · 4 min so far'), findsOneWidget);
  expect(find.text('Any runner with gpu'), findsOneWidget);
  expect(find.text('Next'), findsOneWidget);
  expect(find.text('build-ios log'), findsNothing);
  expect(find.text('Direct · encrypted'), findsOneWidget);
  expect(find.byType(RouteLine), findsOneWidget);
  _expectBuildConversation(tester);
}

void expectFailedRun() {
  expect(find.text('release #41'), findsOneWidget);
  expect(
    find.text('Ship release 2.3 · acme-app · stopped yesterday at 18:31'),
    findsOneWidget,
  );
  expect(find.text('Ask the agent'), findsNothing);
  expect(find.text('Retry'), findsOneWidget);
  expect(find.text('build-ios failed on mac-studio'), findsOneWidget);
  expect(
    find.text(
      'xcodebuild stopped with code 65: no "Apple Distribution" signing '
      'certificate on this runner.',
    ),
    findsOneWidget,
  );
  expect(
    find.text('This step is pinned to mac-studio, so a retry runs there too.'),
    findsOneWidget,
  );
  expect(find.text('office-server · 2 min 4 s'), findsOneWidget);
  expect(find.text('mac-studio · 3 min 12 s'), findsOneWidget);
  expect(find.text('Did not start'), findsOneWidget);
  expect(find.text('Skipped'), findsOneWidget);
  expect(find.byType(RouteLine), findsNothing);
  expect(find.textContaining('** ARCHIVE FAILED **'), findsOneWidget);
}

Future<void> _dismissApprovalPrompt(WidgetTester tester) async {
  await tester.tap(find.text('Deny'));
  await pumpFrames(tester);
}

void main() {
  for (final Size size in <Size>[phoneSize, desktopSize]) {
    testWidgets('running run matches the gallery at ${size.width}', (
      WidgetTester tester,
    ) async {
      await pumpApp(
        tester,
        size: size,
        route: const TaskRunRoute(GalleryRunIds.release42),
        dependencies: buildGalleryDependencies(),
      );

      expectRunningRun(tester);
    });

    testWidgets('failed run matches the gallery at ${size.width}', (
      WidgetTester tester,
    ) async {
      await pumpApp(
        tester,
        size: size,
        route: const TaskRunRoute(GalleryRunIds.release41),
        dependencies: buildGalleryDependencies(),
      );

      expectFailedRun();
    });

    testWidgets('choosing a step shows its agent at ${size.width}', (
      WidgetTester tester,
    ) async {
      await pumpApp(
        tester,
        size: size,
        route: const TaskRunRoute(GalleryRunIds.release42),
        dependencies: buildGalleryDependencies(),
      );
      await _dismissApprovalPrompt(tester);

      await tester.ensureVisible(find.text(galleryPlanStepName));
      await tester.tap(find.text(galleryPlanStepName));
      await pumpFrames(tester);

      expect(find.text(_planSpeech), findsOneWidget);
      expect(find.text(_newestBuildSpeech), findsNothing);
      expect(_readShownEntries(tester), hasLength(1));
    });
  }

  testWidgets('retrying reopens the same run on the same worktree', (
    WidgetTester tester,
  ) async {
    final AppDependencies dependencies = buildGalleryDependencies();
    final AppNavigation navigation = await pumpApp(
      tester,
      size: desktopSize,
      route: const TaskRunRoute(GalleryRunIds.release41),
      dependencies: dependencies,
    );

    await tester.tap(find.text('Retry'));
    await pumpFrames(tester);

    expect(find.text('release #41'), findsOneWidget);
    expect(find.text('Cancel run'), findsOneWidget);
    expect(navigation.routes, const <AppRoute>[
      TaskRunRoute(GalleryRunIds.release41),
    ]);
  });

  testWidgets('cancelling stops the run the page chats with', (
    WidgetTester tester,
  ) async {
    final AppDependencies dependencies = buildGalleryDependencies();
    await pumpApp(
      tester,
      size: desktopSize,
      route: const TaskRunRoute(GalleryRunIds.release42),
      dependencies: dependencies,
    );
    await _dismissApprovalPrompt(tester);

    await tester.tap(find.text('Cancel run'));
    await pumpFrames(tester);

    final Run cancelled = dependencies.taskRepository.findRun(
      GalleryRunIds.release42,
    );
    expect(cancelled.status, RunStatus.cancelled);
    expect(find.text('Retry'), findsOneWidget);
  });
}
