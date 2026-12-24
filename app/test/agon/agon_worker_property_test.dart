import 'dart:math';

import 'package:agent_orchestration/agon/agon_command.dart';
import 'package:agent_orchestration/agon/agon_command_list.dart';
import 'package:agent_orchestration/agon/agon_note.dart';
import 'package:agent_orchestration/agon/agon_worker.dart';
import 'package:agent_orchestration/bridge/codecs/json_values.dart';
import 'package:agent_orchestration/data/app_dependencies.dart';
import 'package:agent_orchestration/data/fakes.dart';
import 'package:agent_orchestration/data/models/agon_action.dart';
import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/shell/app_navigation.dart';
import 'package:flutter_test/flutter_test.dart';

import '../support/app_harness.dart';
import '../support/random_inputs.dart';
import 'support/agon_worker_rig.dart';

const int _failureIterations = 4;
const JsonObject _noArguments = <String, Object?>{};

bool _isOnlyLooking(AgonCommand command) {
  return command is LookUpCommand ||
      command is OpenItemCommand ||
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
        ),
      );
      final AgonWorker worker = AgonWorker(
        dependencies: dependencies,
        navigation: AppNavigation(initialRoute: agonRigStart),
        stage: dependencies.agonStage,
        onTaskAgentAsked: (RunId _, int _) {},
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
