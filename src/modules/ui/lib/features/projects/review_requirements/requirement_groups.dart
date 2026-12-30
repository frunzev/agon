import 'package:agent_orchestration/features/projects/review_requirements/requirement_filters.dart';
import 'package:agent_orchestration/features/projects/review_requirements/requirement_scenarios.dart';
import 'package:agent_orchestration/features/projects/review_requirements/requirements_source.dart';
import 'package:agent_orchestration/shared/data/models/requirement_review.dart';

const String _noRuleText = 'No rule';

typedef ReviewsByRequirement = Map<RequirementKey, RequirementReview>;

final class RequirementGroup {
  RequirementGroup({required this.feature, required this.rule});

  final String feature;
  final String rule;
  final List<RequirementScenario> scenarios = <RequirementScenario>[];

  String get title => rule.isEmpty ? _noRuleText : rule;
}

RequirementKey keyForScenario(
  String repositoryAddress,
  RequirementScenario scenario,
) {
  return RequirementKey(
    repositoryAddress: repositoryAddress,
    feature: scenario.feature,
    scenario: scenario.name,
  );
}

ReviewsByRequirement indexReviews(List<RequirementReview> reviews) {
  return <RequirementKey, RequirementReview>{
    for (final RequirementReview review in reviews) review.key: review,
  };
}

int countNotApproved({
  required LoadedRequirements load,
  required ReviewsByRequirement reviews,
}) {
  int notApprovedCount = 0;
  for (final RequirementScenario scenario in load.scenarios) {
    final RequirementReview? review =
        reviews[keyForScenario(load.repositoryAddress, scenario)];
    if (review == null || !review.isApproved) {
      notApprovedCount += 1;
    }
  }
  return notApprovedCount;
}

List<RequirementGroup> groupMatchingRequirements({
  required LoadedRequirements load,
  required ReviewsByRequirement reviews,
  required RequirementFilters filters,
}) {
  final List<RequirementGroup> groups = <RequirementGroup>[];

  for (final RequirementScenario scenario in load.scenarios) {
    final bool isShown = filters.matches(
      scenario: scenario,
      review: reviews[keyForScenario(load.repositoryAddress, scenario)],
      findings: findAgentFindings(load.findings, scenario),
    );
    if (!isShown) {
      continue;
    }

    final RequirementGroup? last = groups.lastOrNull;
    final bool isSameGroup =
        last != null &&
        last.feature == scenario.feature &&
        last.rule == scenario.rule;
    if (!isSameGroup) {
      groups.add(
        RequirementGroup(feature: scenario.feature, rule: scenario.rule),
      );
    }
    groups.last.scenarios.add(scenario);
  }

  return groups;
}
