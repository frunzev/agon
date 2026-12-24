import 'package:agent_orchestration/data/models/runner.dart';
import 'package:agent_orchestration/screens/chat/message_box_selects.dart';
import 'package:flutter_test/flutter_test.dart';

import '../support/message_box_menus.dart';
import 'agent_choice_steps.dart';
import 'gherkin/feature_model.dart';
import 'gherkin/step_pattern.dart';
import 'main_agent_place_steps.dart';
import 'main_agent_ui_world.dart';
import 'runners_ui_dependencies.dart';
import 'runners_ui_world.dart';

void pairRunners(MainAgentUiWorld world, List<String> runnerNames) {
  world.replaceDependencies(
    buildRunnersUiDependencies(
      runners: <PairedRunner>[
        for (final String name in runnerNames) (name: name, isOnline: true),
      ],
      tasks: const <RunningTask>[],
    ),
  );
}

Future<void> pairTwoRunners(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  pairRunners(world, captures.texts);
}

Future<void> openRunnerChoice(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  await world.openAppIfClosed();
  await openBoxMenu(world.tester, box: agonBox, menuLabel: runnerMenuLabel);
}

Future<void> checkOfferedRunners(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(listMenuOptions(world.tester), captures.texts);
}

Future<void> chooseRunner(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final String runnerName = captures.texts.single;
  pairRunners(world, <String>['office-pc', runnerName]);
  await chooseInAgonBox(
    world,
    menuLabel: runnerMenuLabel,
    optionLabel: runnerName,
  );
}

Future<void> startChatOnRunner(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  await startNewChat(world, captures, table);
  await world.writeToAgon('what is running?');
  await world.letAgonFinish();
}

Future<void> checkChatRunsOn(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(
    world.dependencies.agonRepository.chat!.runsOn,
    SpecificRunner(identifyScenarioRunnerDevice(captures.texts.single)),
  );
}
