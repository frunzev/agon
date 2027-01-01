import 'package:agent_orchestration/features/agents/talk_with_agon/folder_hiding.dart';
import 'package:agent_orchestration/features/agents/talk_with_agon/sandboxed_agon.dart';
import 'package:agent_orchestration/shared/bridge/codecs/json_values.dart';
import 'package:agent_orchestration/shared/data/models/project.dart';
import 'package:agent_orchestration/shared/data/repository/people_facing_refusal.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:flutter_test/flutter_test.dart';

import '../support/app_harness.dart';
import 'gherkin/feature_model.dart';
import 'gherkin/step_pattern.dart';
import 'main_agent_ui_world.dart';

const String _person = 'made-up person';
const String _folder = '/Users/$_person/work/shop';
const String _address = 'local:made-up-device:$_folder';
const JsonObject _projectInFolder = <String, Object?>{
  'name': 'shop',
  'repositories': <JsonObject>[
    <String, Object?>{'address': _address, 'default_branch': 'main'},
  ],
};
const JsonObject _failedRun = <String, Object?>{
  'status': 'failed',
  'failure': <String, Object?>{
    'reason':
        'git clone -- $_folder /Users/$_person/.agon/shop failed: '
        "fatal: destination path '/Users/$_person/.agon/shop' exists",
  },
};

const List<MainAgentUiStep> mainAgentHiddenFolderSteps = <MainAgentUiStep>[
  MainAgentUiStep(
    pattern: 'the project {string} stands in a folder of this computer',
    handler: _putProjectInFolder,
  ),
  MainAgentUiStep(
    pattern: 'Agon looks up the projects',
    handler: _lookUpProjects,
  ),
  MainAgentUiStep(
    pattern: 'Agon looks up a task that failed',
    handler: _lookUpFailedRun,
  ),
  MainAgentUiStep(
    pattern: 'Agon is told why a change failed',
    handler: _failChange,
  ),
  MainAgentUiStep(
    pattern: 'the user asks Agon about {string}',
    handler: _askAboutProject,
  ),
  MainAgentUiStep(
    pattern: 'nothing that Agon reads names the folder',
    handler: _checkNothingNamed,
  ),
  MainAgentUiStep(
    pattern: 'Agon saves a task with a folder that was hidden from it',
    handler: _saveHiddenFolder,
  ),
  MainAgentUiStep(
    pattern: 'the app says that only the user can change this text',
    handler: _checkOnlyUserChanges,
  ),
];

Future<void> _putProjectInFolder(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  world.agon.lookedUp = <JsonObject>[_projectInFolder];
}

Future<void> _lookUpProjects(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) => world.letAgonAct(<String, Object?>{'command': 'list_projects'});

Future<void> _lookUpFailedRun(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  world.agon.lookedUp = _failedRun;
  await world.letAgonAct(<String, Object?>{'command': 'show_run'});
}

Future<void> _failChange(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  world.agon.lookUpProblem = PeopleFacingRefusal(
    'the folder "$_folder" could not be read',
  );
  await world.letAgonAct(<String, Object?>{'command': 'list_projects'});
  expect(world.readLastResult().problem, contains('could not be read'));
}

Future<void> _askAboutProject(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final Project project = world.dependencies.projectRepository
      .listProjects(
        world.dependencies.workspaceRepository.currentWorkspace().id,
      )
      .first;
  await world.openApp(
    ProjectFilesRoute(projectId: project.id, repositoryAddress: _address),
  );
  await world.writeToAgon('what is this?');
  await pumpFrames(world.tester);
}

Future<void> _checkNothingNamed(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final List<String> messages = world.agon.receivedMessages;
  expect(messages.last, contains(hiddenFolderText));
  for (final String message in messages) {
    expect(message, isNot(contains(_person)));
    expect(message, isNot(contains('work/shop')));
  }
}

Future<void> _saveHiddenFolder(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) => world.letAgonAct(<String, Object?>{
  'command': 'create_task',
  'task': <String, Object?>{
    'title': 'Tidy up',
    'details': 'Look at $hiddenFolderText first',
  },
});

Future<void> _checkOnlyUserChanges(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(world.readLastResult().problem, hiddenFolderProblem);
}
