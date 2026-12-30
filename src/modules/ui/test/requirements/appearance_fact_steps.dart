import 'package:agent_orchestration/shared/data/models/library.dart';
import 'package:agent_orchestration/shared/data/models/task.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:agent_orchestration/shared/widgets/fact_list.dart';
import 'package:agent_orchestration/shared/widgets/lead_text.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../support/gallery/gallery_identifiers.dart';
import '../support/shown_text_lines.dart';
import '../support/widget_harness.dart';
import 'appearance_fact_places.dart';
import 'appearance_ui_world.dart';
import 'gherkin/feature_model.dart' hide Rule;
import 'gherkin/step_pattern.dart';

const Size _narrowWindow = Size(narrowestWidth, phoneHeight);

const List<AppearanceUiStep> appearanceFactSteps = <AppearanceUiStep>[
  AppearanceUiStep(pattern: 'a job has several facts', handler: _findJob),
  AppearanceUiStep(pattern: 'a skill has several facts', handler: _findSkill),
  AppearanceUiStep(pattern: 'a rule has several facts', handler: _findRule),
  AppearanceUiStep(
    pattern: 'a runner has several facts',
    handler: _findRunner,
  ),
  AppearanceUiStep(pattern: 'the user opens it', handler: _openItem),
  AppearanceUiStep(
    pattern: 'its facts are the rows of one panel',
    handler: _checkOnePanel,
  ),
  AppearanceUiStep(
    pattern: 'each row starts with the name of the fact',
    handler: _checkRowStarts,
  ),
  AppearanceUiStep(
    pattern: 'all values start at the same place, right of the names',
    handler: _checkValuesAligned,
  ),
  AppearanceUiStep(
    pattern:
        'the panel of facts is too narrow for names and values side by side',
    handler: _narrowWindowDown,
  ),
  AppearanceUiStep(pattern: 'the user opens a skill', handler: _openSkill),
  AppearanceUiStep(
    pattern: 'each value stands under its name',
    handler: _checkValuesUnderNames,
  ),
  AppearanceUiStep(
    pattern: 'no word of a value is cut in two',
    handler: _checkNoCutWords,
  ),
  AppearanceUiStep(
    pattern: 'a job has the details {string}',
    handler: _saveJobWithDetails,
  ),
  AppearanceUiStep(
    pattern: 'a rule has the details {string}',
    handler: _saveRuleWithDetails,
  ),
  AppearanceUiStep(
    pattern: 'the details are plain text above the facts',
    handler: _checkDetailsAboveFacts,
  ),
  AppearanceUiStep(
    pattern: 'no fact is named {string}',
    handler: _checkNoFactNamed,
  ),
];

Future<void> _findJob(
  AppearanceUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  world.itemPage = JobDetailRoute(
    world.dependencies.jobRepository.listJobs().first.id,
  );
}

Future<void> _findSkill(
  AppearanceUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  world.itemPage = SkillDetailRoute(
    world.dependencies.skillRepository.listSkills().first.id,
  );
}

Future<void> _findRule(
  AppearanceUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  world.itemPage = RuleDetailRoute(
    world.dependencies.ruleRepository.listRules().first.id,
  );
}

Future<void> _findRunner(
  AppearanceUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  world.itemPage = const RunnerDetailRoute(GalleryDeviceIds.macStudio);
}

Future<void> _openItem(
  AppearanceUiWorld world,
  StepCaptures captures,
  DataTable table,
) => world.openApp(world.itemPage, size: world.windowSize);

Future<void> _openSkill(
  AppearanceUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  await _findSkill(world, captures, table);
  await _openItem(world, captures, table);
}

Future<void> _narrowWindowDown(
  AppearanceUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  world.windowSize = _narrowWindow;
}

Future<void> _checkOnePanel(
  AppearanceUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expectFactsInOnePanel(world.tester);
}

Future<void> _checkRowStarts(
  AppearanceUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final List<FactPlace> places = readFactPlaces(world.tester);
  double previousBottom = double.negativeInfinity;

  for (final FactPlace place in places) {
    expect(place.name.left, places.first.name.left, reason: place.term);
    expect(place.name.left, lessThan(place.value.left), reason: place.term);
    expect(
      place.name.top,
      greaterThanOrEqualTo(previousBottom),
      reason: place.term,
    );
    previousBottom = place.name.expandToInclude(place.value).bottom;
  }
}

Future<void> _checkValuesAligned(
  AppearanceUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final List<FactPlace> places = readFactPlaces(world.tester);

  for (final FactPlace place in places) {
    expect(place.value.left, places.first.value.left, reason: place.term);
    expect(
      place.value.left,
      greaterThanOrEqualTo(place.name.right),
      reason: place.term,
    );
  }
}

Future<void> _checkValuesUnderNames(
  AppearanceUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  for (final FactPlace place in readFactPlaces(world.tester)) {
    expect(place.value.left, place.name.left, reason: place.term);
    expect(
      place.value.top,
      greaterThanOrEqualTo(place.name.bottom),
      reason: place.term,
    );
  }
}

Future<void> _checkNoCutWords(
  AppearanceUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(listCutWords(world.tester, find.byType(FactList)), isEmpty);
}

Future<void> _saveJobWithDetails(
  AppearanceUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final Task template = world.dependencies.jobRepository.listJobs().first;
  final Task job = await world.dependencies.jobRepository.createJob(
    JobDraft(
      task: TaskDraft(
        title: template.title,
        details: captures.texts.single,
        projectId: template.projectId,
        doer: template.doer,
        runsOn: template.runsOn,
        agentPlace: template.agentPlace,
        skills: template.skills,
        usesAutomaticSkills: template.usesAutomaticSkills,
        approvalPolicy: template.approvalPolicy,
      ),
      schedule: template.schedule!,
    ),
  );
  world.itemPage = JobDetailRoute(job.id);
}

Future<void> _saveRuleWithDetails(
  AppearanceUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final Rule template = world.dependencies.ruleRepository.listRules().first;
  final Rule rule = await world.dependencies.ruleRepository.createRule(
    RuleDraft(
      title: 'Report failing tests',
      details: captures.texts.single,
      scope: template.scope,
    ),
  );
  world.itemPage = RuleDetailRoute(rule.id);
}

Future<void> _checkDetailsAboveFacts(
  AppearanceUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final Rect details = world.tester.getRect(find.byType(LeadText));
  final Rect facts = world.tester.getRect(find.byType(FactList));

  expect(details.bottom, lessThanOrEqualTo(facts.top));
}

Future<void> _checkNoFactNamed(
  AppearanceUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final List<String> terms = <String>[
    for (final FactPlace place in readFactPlaces(world.tester)) place.term,
  ];
  expect(terms, isNot(contains(captures.texts.single)));
}
