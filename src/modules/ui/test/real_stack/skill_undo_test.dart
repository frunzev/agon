import 'dart:io';
import 'dart:math';

import 'package:agent_orchestration/shared/bridge/codecs/run_values.dart'
    as node;
import 'package:agent_orchestration/shared/data/models/library.dart';
import 'package:agent_orchestration/shared/data/models/scope.dart';
import 'package:agent_orchestration/shared/data/repository/skill_repository.dart';
import 'package:flutter_test/flutter_test.dart';

import '../support/random_inputs.dart';
import 'support/real_stack.dart';
import 'support/runner_device.dart';
import 'support/runner_stacks.dart';
import 'support/stack_waiting.dart';
import 'support/task_steps.dart';

const String _skillName = 'release-notes';
const String _title = 'Write the notes';
const int _largestNumber = 100000;

SkillDraft _describeSkill(String instructions) {
  return SkillDraft(
    name: _skillName,
    summary: 'Write release notes',
    instructions: instructions,
    scope: const Scope(workspaces: AllWorkspaces(), projects: AllProjects()),
    usage: SkillUsage.automatic,
    improvement: SkillImprovement.auto,
  );
}

void main() {
  testWidgets(
    'test_skill_undo_property_the_text_from_before_the_agent_comes_back',
    (WidgetTester tester) async {
      final Random random = seededRandom(8150);
      final String ownText = 'List ${random.nextInt(_largestNumber)} changes.';
      final String agentText = 'Read ${random.nextInt(_largestNumber)} files.';
      final (:RealStack stack, :RunnerDevice runner) =
          await openStackWithReadOnlyRunner(tester);
      final SkillRepository skills = stack.dependencies.skillRepository;
      final Skill skill = await askNode(
        tester,
        () => skills.createSkill(_describeSkill(ownText)),
      );
      File('${runner.recordsDirectory.path}/improvement.txt')
          .writeAsStringSync(
            'SKILL IMPROVEMENT: $_skillName'
            r'\n'
            '$agentText'
            r'\n'
            'END SKILL IMPROVEMENT',
          );

      await startNewTaskNow(
        tester,
        stack: stack,
        title: _title,
        details: 'Improve the skill.',
      );
      await waitUntilRunStatus(
        tester,
        stack: stack,
        title: _title,
        status: node.RunStatus.done,
      );
      await waitUntilTrue(
        tester,
        description: 'the text of the agent',
        isReached: () => skills.findSkill(skill.id).instructions == agentText,
      );
      expect(skills.findSkill(skill.id).history, hasLength(1));

      await askNode(tester, () => skills.undoLatestAgentChange(skill.id));

      await waitUntilTrue(
        tester,
        description: 'the earlier text',
        isReached: () => skills.findSkill(skill.id).instructions == ownText,
      );
      await stack.close(tester);
    },
    skip: findRealStackSkipReason() != null,
    timeout: realStackTimeout,
  );
}
