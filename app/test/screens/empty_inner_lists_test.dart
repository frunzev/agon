import 'dart:math';

import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/data/gallery/gallery_chat.dart';
import 'package:agent_orchestration/data/gallery/gallery_identifiers.dart';
import 'package:agent_orchestration/data/gallery/gallery_library.dart';
import 'package:agent_orchestration/data/gallery/gallery_runners.dart';
import 'package:agent_orchestration/data/gallery/gallery_workspaces.dart';
import 'package:agent_orchestration/data/models/conversation.dart';
import 'package:agent_orchestration/data/models/library.dart';
import 'package:agent_orchestration/data/models/project.dart';
import 'package:agent_orchestration/data/models/run.dart';
import 'package:agent_orchestration/data/models/runner.dart';
import 'package:agent_orchestration/presentation/runner_text.dart';
import 'package:agent_orchestration/screens/projects.dart';
import 'package:agent_orchestration/shell/app_route.dart';
import 'package:agent_orchestration/shell/app_section.dart';

import '../support/app_harness.dart';
import '../support/list_harness.dart';
import '../support/random_inputs.dart';

const String _repositoriesMessage =
    "Add a repo so this project's tasks have code to work on.";
const String _tokenNote =
    'Each run gets its own short-lived token for these repos. The token '
    'stops working when the run ends.';
const String _projectRulesNote = 'No rules apply to this project yet.';
const String _chatMessage =
    "The agent's replies and the commands it runs show up here as it works.";
const List<Size> _sizes = <Size>[phoneSize, desktopSize];
const ProjectRoute _acmeAppRoute = ProjectRoute(GalleryProjectIds.acmeApp);
const TaskRunRoute _quietRunRoute = TaskRunRoute(GalleryRunIds.writeApiDocs1);

bool _isShownInQuietRun(ChatMessage message) {
  return message.author == ChatAuthor.you ||
      message.author == ChatAuthor.tool;
}

Project _findAcmeApp() {
  for (final Project project in galleryProjects) {
    if (project.id == GalleryProjectIds.acmeApp) {
      return project;
    }
  }
  throw StateError('the gallery has no acme-app project');
}

void main() {
  testWidgets(
    'test_devices_screen_property_runner_summary_only_with_runners',
    (WidgetTester tester) async {
      final Random random = seededRandom(7201);

      for (int i = 0; i < widgetPropertyIterations; i += 1) {
        final List<Runner> runners = pickRandomRecords(random, galleryRunners);
        await pumpApp(
          tester,
          size: pickOne(random, _sizes),
          route: const SectionRoute(AppSection.devices),
          dependencies: buildDependenciesWithRunners(runners),
        );

        expect(
          find.text('Runners: ${describeRunnerFleet(runners)}'),
          runners.isNotEmpty ? findsOneWidget : findsNothing,
        );
        expect(find.text('No runners yet'), findsNothing);
      }
    },
  );

  testWidgets('test_project_screen_property_empty_only_without_repositories', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(7203);
    final Project acmeApp = _findAcmeApp();

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final List<Repository> repositories = pickRandomRecords(
        random,
        acmeApp.repositories,
      );
      await pumpApp(
        tester,
        size: pickOne(random, _sizes),
        route: _acmeAppRoute,
        dependencies: buildDependenciesWithRepositories(
          projectId: acmeApp.id,
          repositories: repositories,
        ),
      );

      final bool isEmpty = repositories.isEmpty;
      expect(
        find.text('No repos yet'),
        isEmpty ? findsOneWidget : findsNothing,
      );
      expect(
        find.text(_repositoriesMessage),
        isEmpty ? findsOneWidget : findsNothing,
      );
      expect(find.text(_tokenNote), isEmpty ? findsNothing : findsOneWidget);
      expect(find.text('Add repo'), findsOneWidget);
    }
  });

  testWidgets('test_project_rules_section_property_note_only_without_rules', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(7204);
    final Project acmeApp = _findAcmeApp();

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final List<Rule> rules = pickRandomRecords(random, galleryRules);
      final List<Rule> projectRules = findProjectRules(rules, acmeApp);
      await pumpApp(
        tester,
        size: pickOne(random, _sizes),
        route: _acmeAppRoute,
        dependencies: buildDependenciesWithRules(rules),
      );

      expect(
        find.text(_projectRulesNote),
        projectRules.isEmpty ? findsOneWidget : findsNothing,
      );
      expect(find.text('Add rule'), findsOneWidget);
    }
  });

  testWidgets('test_conversation_view_property_empty_only_without_entries', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(7205);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final List<ChatMessage> messages = pickRandomRecords(
        random,
        galleryRunChat,
      );
      final bool hasShownMessage = messages.any(_isShownInQuietRun);
      await pumpApp(
        tester,
        size: pickOne(random, _sizes),
        route: _quietRunRoute,
        dependencies: buildDependenciesWithConversation(
          Conversation(
            runId: GalleryRunIds.writeApiDocs1,
            messages: messages,
            link: RunnerLink.direct,
            linkLostAt: null,
            agentActivity: AgentActivity.idle,
          ),
        ),
      );

      expect(
        find.text('No messages yet'),
        hasShownMessage ? findsNothing : findsOneWidget,
      );
      expect(
        find.text(_chatMessage),
        hasShownMessage ? findsNothing : findsOneWidget,
      );
      expect(find.text('Send'), findsOneWidget);
    }
  });
}
