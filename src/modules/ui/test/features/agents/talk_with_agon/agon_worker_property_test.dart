import 'dart:math';

import 'package:agent_orchestration/features/agents/talk_with_agon/agon_command.dart';
import 'package:agent_orchestration/features/agents/talk_with_agon/agon_command_list.dart';
import 'package:agent_orchestration/features/agents/talk_with_agon/agon_note.dart';
import 'package:agent_orchestration/features/agents/talk_with_agon/agon_worker.dart';
import 'package:agent_orchestration/shared/bridge/codecs/json_values.dart';
import 'package:agent_orchestration/shared/data/app_dependencies.dart';
import 'package:agent_orchestration/shared/data/models/agon_action.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/task.dart';
import 'package:agent_orchestration/shared/navigation/app_navigation.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:agent_orchestration/shared/navigation/app_section.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/app_harness.dart';
import '../../../support/fakes.dart';
import '../../../support/random_inputs.dart';
import 'support/agon_worker_rig.dart';

const int _failureIterations = 4;
const JsonObject _noArguments = <String, Object?>{};

bool _isOnlyLooking(AgonCommand command) {
  return command is LookUpCommand ||
      command is OpenItemCommand ||
      command is OpenSectionCommand ||
      command is ShowTasksCommand ||
      command is DraftWorkflowCommand;
}

void main() {
  testWidgets('test_carry_out_property_unknown_commands_are_refused', (
    WidgetTester tester,
  ) async {
    final AgonWorkerRig rig = AgonWorkerRig();

    for (final String name in <String>['', 'pair_device', 'sign_workflow']) {
      final AgonResult result = await rig.carryOut(tester, name, _noArguments);

      expect(result.command, name);
      expect(result.problem, 'There is no command $name');
    }
  });

  testWidgets('test_carry_out_property_answers_of_agents_change_nothing', (
    WidgetTester tester,
  ) async {
    final AgonWorkerRig rig = AgonWorkerRig();

    for (final MapEntry<String, AgonCommand> command in agonCommands.entries) {
      if (_isOnlyLooking(command.value)) {
        continue;
      }
      final AgonResult result = await rig.worker.carryOut(
        AgonAction(name: command.key, arguments: _noArguments),
        AgonPermission.onlyLooking,
      );

      expect(result.problem, contains('Only the user'), reason: command.key);
      expect(rig.navigation.currentRoute, agonRigStart);
    }
  });

  testWidgets('test_carry_out_property_missing_fields_are_explained', (
    WidgetTester tester,
  ) async {
    for (final MapEntry<String, AgonCommand> command in agonCommands.entries) {
      if (command.value is LookUpCommand ||
          command.key == groupTasksByProjectCommand) {
        continue;
      }
      final AgonResult result = await AgonWorkerRig().carryOut(
        tester,
        command.key,
        _noArguments,
      );

      expect(result.problem, isNotEmpty, reason: command.key);
    }
  });

  testWidgets('test_carry_out_property_a_section_opens_by_its_name', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(90308);
    for (final AppSection section in AppSection.values) {
      final AgonWorkerRig rig = AgonWorkerRig();
      final String unknownName = '${section.label} ${randomText(random)}';

      final AgonResult refused = await rig.carryOut(
        tester,
        'open_section',
        <String, Object?>{'section': unknownName},
      );
      expect(refused.problem, contains(unknownName));
      expect(rig.navigation.currentRoute, agonRigStart);

      final AgonResult opened = await rig.carryOut(
        tester,
        'open_section',
        <String, Object?>{'section': section.label},
      );
      expect(opened.problem, isNull);
      expect(rig.navigation.currentRoute, SectionRoute(section));
    }
  });

  testWidgets('test_carry_out_property_a_change_shows_where_it_happens', (
    WidgetTester tester,
  ) async {
    for (final MapEntry<String, AgonCommand> command in agonCommands.entries) {
      final AgonCommand change = command.value;
      if (change is! ChangeCommand) {
        continue;
      }
      final AgonWorkerRig rig = AgonWorkerRig();

      await rig.carryOut(tester, command.key, _noArguments);

      expect(
        rig.navigation.currentRoute == agonRigStart,
        change.touchesComputer,
        reason: command.key,
      );
    }
  });

  testWidgets('test_carry_out_property_unexpected_failures_are_not_hidden', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(90306);
    for (int i = 0; i < _failureIterations; i += 1) {
      final StateError failure = StateError(randomText(random));
      final AppDependencies base = buildGalleryDependencies();
      final AppDependencies dependencies = replaceRepositories(
        base,
        agonRepository: FakeAgonRepository(
          clock: base.clock,
          answer: (String _) => null,
          lookUp: (AgonAction _) async => throw failure,
          chatRepository: base.chatRepository,
          workspaceRepository: base.workspaceRepository,
        ),
      );
      final AgonWorker worker = AgonWorker(
        dependencies: dependencies,
        navigation: AppNavigation(initialRoute: agonRigStart),
        stage: dependencies.agonStage,
        onTaskAgentAsked: (Task _, RunId _, int _) {},
      );

      await expectLater(
        worker.carryOut(
          AgonAction(name: 'list_tasks', arguments: const <String, Object?>{}),
          AgonPermission.onlyLooking,
        ),
        throwsA(same(failure)),
      );
    }
  });
}
