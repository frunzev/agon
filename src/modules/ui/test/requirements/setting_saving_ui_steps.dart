import 'package:agent_orchestration/shared/data/repository/task_repository.dart';

import '../support/app_harness.dart';
import '../support/random_inputs.dart';
import '../support/screens/out_of_order_saves.dart';
import 'gherkin/feature_model.dart';
import 'gherkin/scenario_running.dart';
import 'gherkin/step_pattern.dart';
import 'main_agent_ui_world.dart';

const int _saveOrderSeed = 1270804;

List<StepDefinition<World>> listSavingSteps<World extends PageUiWorld>() {
  return <StepDefinition<World>>[
    StepDefinition<World>(
      pattern: 'the server starts to answer slowly',
      handler: _holdSaves,
    ),
    StepDefinition<World>(
      pattern: 'the server saves the setting',
      handler: _releaseSave,
    ),
    StepDefinition<World>(
      pattern: 'the server refuses the setting with {string}',
      handler: _refuseSave,
    ),
  ];
}

Future<void> _holdSaves(
  PageUiWorld world,
  StepCaptures captures,
  DataTable table,
) {
  final MainAgentUiWorld app = world.app;
  app.replaceDependencies(
    holdSettingSaves(
      app.dependencies,
      OutOfOrderSaves(seededRandom(_saveOrderSeed)),
    ),
  );
  return app.openApp(app.navigation.currentRoute);
}

Future<void> _releaseSave(
  PageUiWorld world,
  StepCaptures captures,
  DataTable table,
) {
  _findHeldSaves(world).releaseRandomSave();
  return pumpFrames(world.app.tester);
}

Future<void> _refuseSave(
  PageUiWorld world,
  StepCaptures captures,
  DataTable table,
) {
  _findHeldSaves(world).refuseRandomSave(captures.texts.single);
  return pumpFrames(world.app.tester);
}

OutOfOrderSaves _findHeldSaves(PageUiWorld world) {
  final TaskRepository tasks = world.app.dependencies.taskRepository;
  return (tasks as OutOfOrderTaskRepository).saves;
}
