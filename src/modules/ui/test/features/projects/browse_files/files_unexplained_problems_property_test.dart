import 'dart:math';

import 'package:agent_orchestration/features/projects/browse_files/files_page_parts.dart';
import 'package:agent_orchestration/shared/data/models/project.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';
import '../../../support/screens/escaped_problems.dart';
import '../../../support/screens/planned_refusal.dart';
import 'files_screen_pumps.dart';
import 'files_screen_repositories.dart';
import 'files_screen_scenarios.dart';
import 'project_files_screen_steps.dart';
import 'readme_column_inputs.dart';
import 'repository_file_screen_steps.dart';
import 'support/readme_column_steps.dart';

FilesScreenScenario _removeRepositories(FilesScreenScenario scenario) {
  return FilesScreenScenario(
    project: scenario.project.withRepositories(const <Repository>[]),
    route: scenario.route,
    source: scenario.source,
    files: scenario.files,
  );
}

void main() {
  testWidgets('test_project_files_screen_attempt_property_an_unexplained_'
      'problem_escapes', (WidgetTester tester) async {
    final Random random = seededRandom(1051701);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final FilesScreenScenario scenario = randomFilesScreenScenario(random);
      final FormatException problem = randomUnexplainedProblem(random);

      final List<Object> escapedProblems = await collectEscapedProblems(
        () => pumpProjectFilesScenario(
          tester,
          scenario: scenario,
          size: randomScreenSize(random),
          navigation: navigationToProjectFiles(scenario),
          refusals: <FileOperation, Object>{FileOperation.open: problem},
        ),
      );

      expect(escapedProblems, <Object>[problem]);
      expect(find.byType(FilesProblem), findsNothing);
    }
  });

  testWidgets('test_project_files_screen_find_repository_property_refuses_a_'
      'removed_repository', (WidgetTester tester) async {
    final Random random = seededRandom(1051702);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final FilesScreenScenario scenario = _removeRepositories(
        randomRunnerScenario(random),
      );

      final List<Object> escapedProblems = await collectEscapedProblems(
        () => pumpProjectFilesAt(
          tester,
          scenario: scenario,
          size: randomScreenSize(random),
        ),
      );

      expect(escapedProblems, <Matcher>[isStateError]);
    }
  });

  testWidgets('test_read_readme_property_an_unexplained_problem_escapes', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(1051703);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final ReadmeSetup setup = randomReadmeSetupWithReadme(random);
      final FormatException problem = randomUnexplainedProblem(random);
      setup.files.refusals[FileOperation.read] = problem;

      final List<Object> escapedProblems = await collectEscapedProblems(
        () => pumpReadmeColumnAndRevealRoot(tester, setup.tree),
      );

      expect(escapedProblems, <Object>[problem]);
      expect(find.byType(FilesProblem), findsNothing);
    }
  });

  testWidgets('test_repository_file_screen_read_file_property_an_unexplained_'
      'problem_escapes', (WidgetTester tester) async {
    final Random random = seededRandom(1051704);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final FilePage page = randomFilePage(random);
      final FormatException problem = randomUnexplainedProblem(random);

      final List<Object> escapedProblems = await collectEscapedProblems(
        () => pumpUnreadableFilePage(
          tester,
          page: page,
          size: randomSmallScreenSize(random),
          problem: problem,
        ),
      );

      expect(escapedProblems, <Object>[problem]);
      expect(find.byType(FilesProblem), findsNothing);
    }
  });
}
