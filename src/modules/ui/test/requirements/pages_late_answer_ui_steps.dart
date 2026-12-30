import 'package:agent_orchestration/shared/data/app_dependencies.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:agent_orchestration/shared/navigation/app_section.dart';

import '../support/app_harness.dart';
import '../support/screens/planned_refusal.dart';
import '../support/screens/refusing_place_repositories.dart';
import 'gherkin/feature_model.dart';
import 'gherkin/scenario_running.dart';
import 'gherkin/step_pattern.dart';
import 'more_ui_steps.dart';
import 'pages_ui_steps.dart';

const List<StepDefinition<PagesUiWorld>> pagesLateAnswerSteps =
    <StepDefinition<PagesUiWorld>>[
      StepDefinition<PagesUiWorld>(
        pattern: 'the app server answers late',
        handler: _holdAnswers,
      ),
      StepDefinition<PagesUiWorld>(
        pattern: 'the user chooses the workspace {string} in the list',
        handler: _chooseWorkspace,
      ),
      StepDefinition<PagesUiWorld>(
        pattern: 'the user goes to the section {string}',
        handler: _goToSection,
      ),
      StepDefinition<PagesUiWorld>(
        pattern: 'the late answer comes',
        handler: _giveLateAnswer,
      ),
    ];

Future<void> _holdAnswers(
  PagesUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final AppDependencies dependencies = world.app.dependencies;
  final PlannedRefusal answer = PlannedRefusal()
    ..heldAnswer = world.lateAnswer;
  world.app.replaceDependencies(
    replaceRepositories(
      dependencies,
      workspaceRepository: RefusingWorkspaceRepository(
        stored: dependencies.workspaceRepository,
        refusal: answer,
      ),
      pairingRepository: RefusingPairingRepository(
        stored: dependencies.pairingRepository,
        refusal: answer,
      ),
    ),
  );
}

Future<void> _chooseWorkspace(
  PagesUiWorld world,
  StepCaptures captures,
  DataTable table,
) => chooseListedWorkspace(world.app, captures.texts.single);

Future<void> _goToSection(
  PagesUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final AppSection section = AppSection.values.singleWhere(
    (AppSection section) => section.label == captures.texts.single,
  );
  world.app.navigation.openSection(SectionRoute(section));
  await pumpFrames(world.app.tester);
}

Future<void> _giveLateAnswer(
  PagesUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  world.lateAnswer.complete();
  await pumpFrames(world.app.tester);
}
