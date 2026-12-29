import 'dart:math';

import 'package:flutter_test/flutter_test.dart';

import '../support/gallery/gallery_files.dart';
import '../support/random_inputs.dart';
import 'bound_features.dart';
import 'gherkin/feature_model.dart';
import 'gherkin/literal_variation.dart';
import 'gherkin/scenario_running.dart';
import 'page_ui_steps.dart';
import 'project_file_kind_ui_steps.dart';
import 'project_files_list_ui_steps.dart';
import 'project_files_press_ui_steps.dart';
import 'project_files_task_ui_steps.dart';
import 'project_files_ui_steps.dart';
import 'project_files_ui_world.dart';
import 'random_runner_literals.dart';
import 'ui_scenarios.dart';

const int _mostFolders = 3;
const int _variedNameCount = 9;
const String _pathSeparator = '/';
const List<String> _pressScenarios = <String>[
  'The files are looked for again',
  'The devices open from files that no online runner holds',
  'A folder opens and closes in the list',
  'A file opens from the list and its path leads back',
  'The user reads the files of another repository',
  'The user reads the files of another branch',
  'The open folders stay while the next file loads',
  'A deleted folder leaves the list when the next file opens',
];

Future<void> _runProjectFilesScenario(WidgetTester tester, Scenario scenario) {
  return runScenario<ProjectFilesUiWorld>(
    scenario: scenario,
    steps: <ProjectFilesUiStep>[
      ...projectFilesSteps,
      ...projectFilesListSteps,
      ...projectFilesPressSteps,
      ...projectFilesTaskSteps,
      ...projectFileKindSteps,
    ],
    world: ProjectFilesUiWorld(tester: tester),
  );
}

Map<String, String> _randomNames(Random random) {
  final [
    String runner,
    String project,
    String folder,
    String file,
    String otherFile,
    String branch,
    String repository,
    String otherFolder,
    String innerFile,
  ] = randomDistinctTexts(
    random,
    count: _variedNameCount,
    generateText: randomRunnerName,
  );
  return <String, String>{
    'office-pc': runner,
    'api': project,
    'src': folder,
    'main.rs': file,
    'src/main.rs': '$folder$_pathSeparator$file',
    'login.rs': otherFile,
    'index.html': otherFile,
    'docs': otherFolder,
    'guide.md': innerFile,
    'docs/guide.md': '$otherFolder$_pathSeparator$innerFile',
    'fix-login': branch,
    'acme/web': 'acme$_pathSeparator$repository',
  };
}

void main() {
  final List<Scenario> scenarios = selectUiScenarios(projectFilesFeatureFile);
  for (final Scenario scenario in scenarios) {
    testWidgets(scenario.name, (WidgetTester tester) async {
      await _runProjectFilesScenario(tester, scenario);
    });
  }

  testWidgets('test_copy_path_property_copies_the_path_of_any_file', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(1828001);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final ProjectFilesUiWorld world = ProjectFilesUiWorld(tester: tester);
      final String path = pickOne(random, galleryRepositoryFiles).path;
      await openProjectFile(world, projectName: 'acme-app', path: path);

      await pressOn(tester, findPressable('Copy path'));

      expect(world.copiedTexts, <String>[path]);
    }
  });

  testWidgets('test_files_page_property_every_press_works_for_any_names', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(1828002);
    for (final String scenarioName in _pressScenarios) {
      final Scenario scenario = scenarios.singleWhere(
        (Scenario scenario) => scenario.name == scenarioName,
      );

      await _runProjectFilesScenario(
        tester,
        varyScenarioLiterals(scenario, _randomNames(random)),
      );
    }
  });

  testWidgets('test_path_of_a_file_property_every_part_leads_back', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(1828003);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final ProjectFilesUiWorld world = ProjectFilesUiWorld(tester: tester);
      final List<String> pathNames = randomDistinctTexts(
        random,
        count: 1 + random.nextInt(_mostFolders + 1),
        generateText: randomRunnerName,
      );
      await world.addProjectWithFiles('api', <String>[
        pathNames.join(_pathSeparator),
      ]);
      await world.openFiles('api');
      for (final String pathName in pathNames) {
        await pressFileRow(tester, pathName);
      }

      final Finder pathParts = findPathParts();
      expect(pathParts, findsNWidgets(pathNames.length));
      final int pressedPart = random.nextInt(pathNames.length);
      await expectLeadsBack(tester, pathParts.at(pressedPart));
    }
  });
}
