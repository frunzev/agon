import 'package:agent_orchestration/shared/data/models/unconfirmed_item.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:agent_orchestration/shared/navigation/app_section.dart';
import 'package:flutter_test/flutter_test.dart';

import '../support/app_harness.dart';
import '../support/fakes.dart';
import 'bound_features.dart';
import 'gherkin/feature_model.dart';
import 'gherkin/scenario_running.dart';
import 'gherkin/step_pattern.dart';
import 'main_agent_ui_world.dart';
import 'page_ui_steps.dart';
import 'ui_scenarios.dart';

final class ConfirmWorkUiWorld implements PageUiWorld {
  ConfirmWorkUiWorld({required WidgetTester tester})
    : app = MainAgentUiWorld(tester: tester);

  @override
  final MainAgentUiWorld app;
  late FakeUnconfirmedWorkRepository repository;

  void waitForRule(String title, {required String details}) {
    repository = FakeUnconfirmedWorkRepository(<UnconfirmedItem>[
      UnconfirmedItem(
        kind: UnconfirmedKind.rule,
        itemId: title,
        name: title,
        isFinished: false,
        facts: <UnconfirmedFact>[
          UnconfirmedFact(label: 'Title', text: title),
          UnconfirmedFact(label: 'Details', text: details),
        ],
        fingerprint: title,
      ),
    ]);
    app.replaceDependencies(
      replaceRepositories(
        app.dependencies,
        unconfirmedWorkRepository: repository,
      ),
    );
  }
}

Future<void> _waitForRule(
  ConfirmWorkUiWorld world,
  StepCaptures captures,
  DataTable _,
) async {
  world.waitForRule(captures.texts.single, details: '');
}

Future<void> _sayInRule(
  ConfirmWorkUiWorld world,
  StepCaptures captures,
  DataTable _,
) async {
  final UnconfirmedItem rule = world.repository.listUnconfirmed().single;
  world.waitForRule(rule.name, details: captures.texts.single);
}

Future<void> _openItem(
  ConfirmWorkUiWorld world,
  StepCaptures captures,
  DataTable _,
) async {
  await world.app.openApp(const SectionRoute(AppSection.approvals));
  await pressOn(world.app.tester, find.text(captures.texts.single));
}

Future<void> _pressAndCheckNothingWaits(
  ConfirmWorkUiWorld world,
  StepCaptures captures,
  DataTable _,
) async {
  final String title = world.repository.listUnconfirmed().single.name;
  await pressOn(world.app.tester, findPressable(captures.texts.single));
  expect(world.repository.listUnconfirmed(), isEmpty);
  expect(find.text(title), findsNothing);
}

final List<StepDefinition<ConfirmWorkUiWorld>> _steps =
    <StepDefinition<ConfirmWorkUiWorld>>[
      const StepDefinition<ConfirmWorkUiWorld>(
        pattern: 'the rule {string} waits to be confirmed',
        handler: _waitForRule,
      ),
      const StepDefinition<ConfirmWorkUiWorld>(
        pattern: 'it says {string}',
        handler: _sayInRule,
      ),
      const StepDefinition<ConfirmWorkUiWorld>(
        pattern: 'the user opens {string} on Approvals',
        handler: _openItem,
      ),
      const StepDefinition<ConfirmWorkUiWorld>(
        pattern:
            'after the user presses {string} nothing waits to be confirmed',
        handler: _pressAndCheckNothingWaits,
      ),
      ...listPageSteps<ConfirmWorkUiWorld>(),
    ];

void main() {
  for (final Scenario scenario in selectUiScenarios(confirmWorkFeatureFile)) {
    testWidgets(scenario.name, (WidgetTester tester) async {
      await runScenario<ConfirmWorkUiWorld>(
        scenario: scenario,
        steps: _steps,
        world: ConfirmWorkUiWorld(tester: tester),
      );
    });
  }
}
