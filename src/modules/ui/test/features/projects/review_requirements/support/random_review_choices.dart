import 'dart:math';

import 'package:agent_orchestration/shared/data/models/requirement_review.dart';

import 'random_requirements.dart';

const int _addressCount = 2;
const int _featureCount = 2;
const int _scenarioCount = 3;

typedef ReviewStanding = ({RequirementImportance? importance, bool approved});

RequirementKey randomRequirementKey(Random random) {
  return RequirementKey(
    repositoryAddress: 'github.com/acme/repo${random.nextInt(_addressCount)}',
    feature: 'feature${random.nextInt(_featureCount)}.feature',
    scenario: 'Scenario: case ${random.nextInt(_scenarioCount)}',
  );
}

RequirementReviewChoice randomReviewChoice(Random random) {
  return RequirementReviewChoice(
    key: randomRequirementKey(random),
    importance: randomImportance(random),
    approved: random.nextBool(),
  );
}

void recordChoice(
  Map<RequirementKey, ReviewStanding> standings,
  RequirementReviewChoice choice,
) {
  if (choice.importance == null && !choice.approved) {
    standings.remove(choice.key);
    return;
  }
  standings[choice.key] = (
    importance: choice.importance,
    approved: choice.approved,
  );
}

Map<RequirementKey, ReviewStanding> readStandings(
  List<RequirementReview> reviews,
) {
  return <RequirementKey, ReviewStanding>{
    for (final RequirementReview review in reviews)
      review.key: (importance: review.importance, approved: review.isApproved),
  };
}
