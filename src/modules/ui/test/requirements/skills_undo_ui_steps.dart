import 'package:agent_orchestration/shared/data/models/library.dart';
import 'package:flutter_test/flutter_test.dart';

import '../support/fakes.dart';
import 'gherkin/feature_model.dart';
import 'gherkin/step_pattern.dart';
import 'main_agent_ui_world.dart';
import 'page_ui_steps.dart';

const String _earlierInstructions = 'Upload it by hand.';

const List<MainAgentUiStep> skillsUndoSteps = <MainAgentUiStep>[
  MainAgentUiStep(
    pattern: 'an agent changed the instructions of {string}',
    handler: _changeInstructions,
  ),
  MainAgentUiStep(
    pattern: 'no agent has changed {string}',
    handler: _checkUnchanged,
  ),
  MainAgentUiStep(
    pattern: '{string} has its earlier instructions again',
    handler: _checkEarlierInstructions,
  ),
];

Future<void> _changeInstructions(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  rememberInstructions(world, captures.texts.single, _earlierInstructions);
}

Future<void> _checkUnchanged(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final Skill skill = findNamedSkill(
    world.dependencies,
    captures.texts.single,
  );
  expect(skill.history, isEmpty);
}

Future<void> _checkEarlierInstructions(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(
    findNamedSkill(world.dependencies, captures.texts.single).instructions,
    _earlierInstructions,
  );
}

void rememberInstructions(
  MainAgentUiWorld world,
  String skillName,
  String instructions,
) {
  final FakeSkillRepository skills =
      world.dependencies.skillRepository as FakeSkillRepository;
  skills.rememberEarlierInstructions(
    findNamedSkill(world.dependencies, skillName).id,
    instructions,
  );
}
