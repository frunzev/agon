import 'dart:math';

import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/library.dart';
import 'package:agent_orchestration/shared/data/repository/people_facing_refusal.dart';
import 'package:agent_orchestration/shared/data/repository/record_not_found.dart';
import 'package:agent_orchestration/shared/data/rules/naming.dart';
import 'package:agent_orchestration/shared/data/rules/skill_records.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/gallery/gallery_library.dart';
import '../../../support/random_inputs.dart';

const SkillId _unlistedSkillId = SkillId('unlisted-skill');
const List<String> _invalidNames = <String>['', 'Upper', 'with space'];

List<Skill> _randomListedSkills(Random random) {
  return <Skill>[
    for (final Skill skill in gallerySkills)
      if (random.nextBool()) skill,
  ];
}

String _randomCandidateName(Random random) {
  final int choice = random.nextInt(3);
  if (choice == 0) {
    return pickOne(random, gallerySkills).name;
  }
  if (choice == 1) {
    return pickOne(random, _invalidNames);
  }
  return 'free-${random.nextInt(100000)}';
}

bool _isNameTaken(String name, List<Skill> skills) {
  return skills.any((Skill skill) => skill.name == name);
}

void main() {
  test('test_find_skill_by_id_property_finds_listed_and_refuses_others', () {
    final Random random = seededRandom(9304);

    for (int i = 0; i < propertyIterations; i += 1) {
      final List<Skill> skills = _randomListedSkills(random);

      for (final Skill skill in skills) {
        expect(findSkillById(skills, skill.id), same(skill));
      }
      expect(
        () => findSkillById(skills, _unlistedSkillId),
        throwsA(
          isA<RecordNotFound>().having(
            (RecordNotFound error) => error.kind,
            'kind',
            'skill',
          ),
        ),
      );
    }
  });

  test(
    'test_require_creatable_skill_name_property_refuses_bad_or_taken_names',
    () {
      final Random random = seededRandom(9305);

      for (int i = 0; i < propertyIterations; i += 1) {
        final List<Skill> skills = _randomListedSkills(random);
        final String name = _randomCandidateName(random);
        final bool isRefused =
            describeNameProblem(name) != null || _isNameTaken(name, skills);

        if (isRefused) {
          expect(
            () =>
                requireCreatableSkillName(name: name, existingSkills: skills),
            throwsA(isA<PeopleFacingRefusal>()),
          );
        } else {
          requireCreatableSkillName(name: name, existingSkills: skills);
        }
      }
    },
  );

  test(
    'test_require_updatable_skill_property_returns_original_keeping_own_name',
    () {
      final Random random = seededRandom(9306);

      for (int i = 0; i < propertyIterations; i += 1) {
        final List<Skill> skills = _randomListedSkills(random);
        if (skills.isEmpty) {
          continue;
        }
        final Skill original = pickOne(random, skills);
        final List<Skill> otherSkills = <Skill>[
          for (final Skill skill in skills)
            if (skill.id != original.id) skill,
        ];
        final String name = random.nextBool()
            ? original.name
            : _randomCandidateName(random);
        final bool isRefused =
            describeNameProblem(name) != null ||
            _isNameTaken(name, otherSkills);

        if (isRefused) {
          expect(
            () => requireUpdatableSkill(
              skillId: original.id,
              name: name,
              skills: skills,
            ),
            throwsA(isA<PeopleFacingRefusal>()),
          );
        } else {
          final Skill found = requireUpdatableSkill(
            skillId: original.id,
            name: name,
            skills: skills,
          );
          expect(found, same(original));
        }
      }
    },
  );
}
