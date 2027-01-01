import 'dart:math';

import 'package:agent_orchestration/features/agents/talk_with_agon/agon_place_select.dart';
import 'package:agent_orchestration/features/agents/talk_with_agon/agon_places.dart';
import 'package:agent_orchestration/shared/chat/unsent_message_note.dart';
import 'package:agent_orchestration/shared/data/models/agon_chat.dart';
import 'package:agent_orchestration/shared/data/models/agon_placement.dart';
import 'package:agent_orchestration/shared/data/models/workspace.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:agent_orchestration/shared/navigation/app_section.dart';
import 'package:flutter_test/flutter_test.dart';

import '../features/main_window/settings/support/settings_screen_harness.dart';
import '../support/app_harness.dart';
import '../support/random_inputs.dart';
import '../support/screens/random_page_windows.dart';
import 'bound_features.dart';
import 'gherkin/feature_model.dart';
import 'gherkin/scenario_running.dart';
import 'main_agent_answer_steps.dart';
import 'main_agent_ask_ui_steps.dart';
import 'main_agent_change_ui_steps.dart';
import 'main_agent_hidden_folder_steps.dart';
import 'main_agent_kept_away_steps.dart';
import 'main_agent_mention_steps.dart';
import 'main_agent_once_ui_steps.dart';
import 'main_agent_place_ui_steps.dart';
import 'main_agent_restart_ui_steps.dart';
import 'main_agent_sandbox_steps.dart';
import 'main_agent_sight_ui_steps.dart';
import 'main_agent_switch_ui_steps.dart';
import 'main_agent_talk_ui_steps.dart';
import 'main_agent_task_state_ui_steps.dart';
import 'main_agent_ui_world.dart';
import 'main_agent_unsent_ui_steps.dart';
import 'main_agent_work_ui_steps.dart';
import 'main_agent_workspace_ui_steps.dart';
import 'more_ui_steps.dart';
import 'page_ui_steps.dart';
import 'pages_ui_steps.dart';
import 'random_runner_literals.dart';
import 'ui_scenarios.dart';

const int _placeChanges = 3;
const List<String> _ideas = <String>[
  'What needs me?',
  'What is running?',
  'Build a new workflow',
  'Run the tests every night',
];

void main() {
  for (final Scenario scenario in selectUiScenarios(mainAgentFeatureFile)) {
    testWidgets(scenario.name, (WidgetTester tester) async {
      await runScenario<MainAgentUiWorld>(
        scenario: scenario,
        steps: <MainAgentUiStep>[
          ...listMainAgentTalkSteps(),
          ...listMainAgentAnswerSteps(),
          ...listMainAgentSandboxSteps(),
          ...listMainAgentKeptAwaySteps(),
          ...mainAgentHiddenFolderSteps,
          ...listMainAgentMentionSteps(),
          ...listMainAgentPlaceSteps(),
          ...listMainAgentWorkSteps(),
          ...mainAgentSightSteps,
          ...listMainAgentChangeSteps(),
          ...listMainAgentWorkspaceSteps(),
          ...mainAgentAskSteps,
          ...mainAgentUnsentSteps,
          ...mainAgentSwitchSteps,
          ...mainAgentOnceSteps,
          ...mainAgentTaskStateSteps,
          ...mainAgentRestartSteps,
        ],
        world: MainAgentUiWorld(tester: tester),
      );
    });
  }

  testWidgets('test_choose_idea_property_agon_gets_exactly_the_pressed_one', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(1827901);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final MainAgentUiWorld world = MainAgentUiWorld(tester: tester);
      final String idea = pickOne(random, _ideas);
      await world.openAgon();

      await pressOn(tester, findPressable(idea));
      await world.letAgonFinish();

      expect(readAgonRequests(world), <String>[idea]);
      expect(findPressable(idea), findsNothing);
    }
  });

  testWidgets('test_pick_place_property_the_chat_stands_at_the_last_one', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(2036201);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final MainAgentUiWorld world = MainAgentUiWorld(tester: tester);
      final List<AgonPlacement> places = <AgonPlacement>[
        for (int change = 0; change < _placeChanges; change += 1)
          pickOne(random, AgonPlacement.values),
      ];
      await world.openAgon();

      for (final AgonPlacement place in places) {
        await pickPlace(tester, place.label);
      }

      final AgonPlaceSelect select = tester.widget(
        find.byType(AgonPlaceSelect),
      );
      final bool isPopup = places.last == AgonPlacement.popup;
      expect(select.placement, places.last);
      expect(find.byType(AgonPopup), findsNWidgets(isPopup ? 1 : 0));
      expect(find.byType(AgonPanel), findsNWidgets(isPopup ? 0 : 1));
    }
  });

  testWidgets('test_switch_workspace_property_the_page_names_the_chosen_one', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(2036202);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final MainAgentUiWorld world = MainAgentUiWorld(tester: tester);
      world.windowSize = randomPageWindowSize(random);
      final List<Workspace> workspaces = await createRandomWorkspaces(
        random,
        world.dependencies,
      );
      final String chosenName = pickOne(random, workspaces).name;
      await world.openApp(const SectionRoute(AppSection.projects));

      await openWorkspaces(world);
      await chooseListedWorkspace(world, chosenName);

      expect(findWorkspaceName(chosenName), findsWidgets);
    }
  });

  testWidgets('test_stop_property_agon_answers_the_next_message_again', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(1827902);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final MainAgentUiWorld world = MainAgentUiWorld(tester: tester);
      final List<String> messages = <String>[
        randomTaskTitle(random),
        randomTaskTitle(random),
      ];
      world.agon.keepWorking();
      await world.writeToAgon(messages.first);
      await stopAgon(world);
      expect(world.dependencies.agonRepository.chat?.turn, AgonTurn.stopped);

      await world.writeToAgon(messages.last);
      await world.letAgonFinish();

      expect(readAgonRequests(world), messages);
    }
  });

  testWidgets('test_send_property_an_unsent_message_is_never_lost', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(1844101);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final MainAgentUiWorld world = MainAgentUiWorld(tester: tester);
      final String message = randomTaskTitle(random);
      world.agon.sendingProblem = silentServerProblem;
      await world.openApp(pageWithoutTryAgain);
      await world.writeToAgon(message);
      await pumpFrames(tester);
      expect(world.navigation.agonMessage.text, message);
      expect(readAgonRequests(world), isEmpty);

      world.agon.sendingProblem = null;
      await pressOn(tester, findPressable(sendAgainLabel));
      await world.letAgonFinish();

      expect(readAgonRequests(world), <String>[message]);
      expect(world.navigation.agonMessage.text, isEmpty);
    }
  });
}
