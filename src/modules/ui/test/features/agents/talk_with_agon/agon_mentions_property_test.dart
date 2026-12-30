import 'dart:math';

import 'package:agent_orchestration/features/agents/talk_with_agon/agon_mentions.dart';
import 'package:agent_orchestration/shared/data/app_dependencies.dart';
import 'package:agent_orchestration/shared/data/models/library.dart';
import 'package:agent_orchestration/shared/data/models/message_suggestion.dart';
import 'package:agent_orchestration/shared/data/models/project.dart';
import 'package:agent_orchestration/shared/data/models/task.dart';
import 'package:agent_orchestration/shared/data/rules/item_mentions.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/fakes/gallery_dependencies.dart';
import '../../../support/random_inputs.dart';

void main() {
  test('test_list_agon_mentions_property_every_item_can_be_mentioned', () {
    final Random random = seededRandom(91041);
    final AppDependencies dependencies = buildGalleryDependencies();
    final List<MessageSuggestion> mentionable = listAgonMentions(dependencies);
    final List<String> names = <String>[
      for (final Task job in dependencies.jobRepository.listJobs()) job.title,
      for (final Project project
          in dependencies.projectRepository.listProjects(
            dependencies.workspaceRepository.currentWorkspace().id,
          ))
        project.name,
      for (final Skill skill in dependencies.skillRepository.listSkills())
        skill.name,
      for (final Rule rule in dependencies.ruleRepository.listRules())
        rule.title,
    ];

    for (int i = 0; i < propertyIterations; i += 1) {
      final String name = pickOne(random, names);
      final List<MessageSuggestion> found = findMentions(
        typedText: 'Look at @${name.split(' ').first}',
        mentionable: mentionable,
      );

      expect(
        found.map((MessageSuggestion item) => item.label),
        contains(name),
      );
    }
  });
}
