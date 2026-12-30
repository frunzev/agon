import 'package:agent_orchestration/shared/bridge/codecs/json_values.dart';
import 'package:agent_orchestration/shared/data/app_dependencies.dart';
import 'package:agent_orchestration/shared/data/models/approval.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';

import 'gherkin/feature_model.dart';
import 'gherkin/step_pattern.dart';
import 'main_agent_page_steps.dart';
import 'main_agent_task_chat_steps.dart';
import 'main_agent_ui_world.dart';

typedef _ChangeWriting = JsonObject Function(AppDependencies dependencies);

List<MainAgentUiStep> listMainAgentChangeSteps() {
  return <MainAgentUiStep>[
    MainAgentUiStep(
      pattern: 'Agon turns off a rule',
      handler: _letAgonChange(_turnOffRule),
    ),
    MainAgentUiStep(
      pattern: 'Agon makes a folder for a new project',
      handler: _letAgonChange(_makeFolder),
    ),
    MainAgentUiStep(
      pattern: 'Agon makes the workspace ask before pushes',
      handler: _letAgonChange(_askBeforePushes),
    ),
    const MainAgentUiStep(
      pattern: 'Agon stops the run of {string}',
      handler: _letAgonStopRun,
    ),
  ];
}

JsonObject _turnOffRule(AppDependencies dependencies) {
  final RuleId ruleId = dependencies.ruleRepository.listRules().first.id;
  return <String, Object?>{
    'command': 'set_rule_enabled',
    'rule_id': ruleId.value,
    'enabled': false,
  };
}

JsonObject _makeFolder(AppDependencies _) {
  return const <String, Object?>{
    'command': 'create_local_folder',
    'parent': '/projects',
    'name': 'site',
  };
}

JsonObject _askBeforePushes(AppDependencies dependencies) {
  final WorkspaceId workspaceId = dependencies.workspaceRepository
      .currentWorkspace()
      .id;
  return <String, Object?>{
    'command': 'change_workspace_approval_policy',
    'workspace_id': workspaceId.value,
    'approval_policy': ApprovalPolicy.askBeforeRiskyActions.wireName,
  };
}

Future<void> _carryOut(MainAgentUiWorld world, JsonObject change) async {
  world.answerWithActions(<JsonObject>[change]);
  await world.writeToAgon('change it');
  await world.letAgonFinish();
}

MainAgentStepHandler _letAgonChange(_ChangeWriting writeChange) {
  return (
    MainAgentUiWorld world,
    StepCaptures captures,
    DataTable table,
  ) async {
    await _carryOut(world, writeChange(world.dependencies));
  };
}

Future<void> _letAgonStopRun(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final RunId runId = await startTaskNamed(world, captures.texts.single);
  await _carryOut(world, <String, Object?>{
    'command': 'cancel_run',
    'run_id': runId.value,
  });
}
