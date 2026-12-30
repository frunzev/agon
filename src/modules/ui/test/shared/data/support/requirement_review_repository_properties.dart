import 'dart:math';

import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/requirement_review.dart';
import 'package:agent_orchestration/shared/data/repository/requirement_review_repository.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../features/projects/review_requirements/support/random_review_choices.dart';
import '../../../support/random_inputs.dart';

const int _repositoryCount = 40;
const int _largestChoiceCount = 12;
const List<ProjectId> _projectIds = <ProjectId>[
  ProjectId('project-a'),
  ProjectId('project-b'),
];

typedef RequirementReviewRepositoryBuilder =
    RequirementReviewRepository Function();

Future<void> expectKeepsTheLastChoiceOfEachProject(
  Random random, {
  required RequirementReviewRepositoryBuilder buildRepository,
}) async {
  for (int i = 0; i < _repositoryCount; i += 1) {
    final RequirementReviewRepository repository = buildRepository();
    final Map<ProjectId, Map<RequirementKey, ReviewStanding>> expected =
        <ProjectId, Map<RequirementKey, ReviewStanding>>{
          for (final ProjectId projectId in _projectIds)
            projectId: <RequirementKey, ReviewStanding>{},
        };

    final int choiceCount = random.nextInt(_largestChoiceCount);
    for (int j = 0; j < choiceCount; j += 1) {
      final ProjectId projectId = pickOne(random, _projectIds);
      final RequirementReviewChoice choice = randomReviewChoice(random);
      recordChoice(expected[projectId]!, choice);

      final List<RequirementReview> saved = await repository.saveReview(
        projectId: projectId,
        choice: choice,
      );

      expect(readStandings(saved), expected[projectId]);
      expect(saved.length, expected[projectId]!.length);
    }

    for (final ProjectId projectId in _projectIds) {
      final List<RequirementReview> listed = await repository.listReviews(
        projectId,
      );
      expect(readStandings(listed), expected[projectId]);
      expect(listed.clear, throwsUnsupportedError);
    }
  }
}
