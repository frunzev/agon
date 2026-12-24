import 'package:flutter/widgets.dart';

import 'package:agent_orchestration/data/models/requirement_review.dart';
import 'package:agent_orchestration/screens/requirements/requirement_filters.dart';
import 'package:agent_orchestration/screens/requirements/requirement_row.dart';
import 'package:agent_orchestration/screens/requirements/requirement_scenarios.dart';
import 'package:agent_orchestration/screens/requirements/requirements_source.dart';
import 'package:agent_orchestration/theme/app_spacing.dart';
import 'package:agent_orchestration/theme/theme_context.dart';

const String _noMatchText = 'No scenario matches these filters.';
const String _noRuleText = 'No rule';
const String _groupSeparator = '  ›  ';

final class RequirementTotals {
  const RequirementTotals({
    required this.scenarios,
    required this.approved,
    required this.checked,
    required this.tests,
    required this.importanceNotSet,
  });

  final int scenarios;
  final int approved;
  final int checked;
  final int tests;
  final int importanceNotSet;
}

RequirementKey keyForScenario(
  String repositoryAddress,
  RequirementScenario s,
) {
  return RequirementKey(
    repositoryAddress: repositoryAddress,
    feature: s.feature,
    scenario: s.name,
  );
}

Map<RequirementKey, RequirementReview> indexReviews(
  List<RequirementReview> reviews,
) {
  final Map<RequirementKey, RequirementReview> index =
      <RequirementKey, RequirementReview>{};
  for (final RequirementReview review in reviews) {
    index[review.key] = review;
  }
  return index;
}

RequirementTotals countRequirementTotals({
  required LoadedRequirements load,
  required Map<RequirementKey, RequirementReview> reviews,
}) {
  int approved = 0;
  int checked = 0;
  int tests = 0;
  int importanceNotSet = 0;
  for (final RequirementScenario scenario in load.scenarios) {
    final RequirementReview? review =
        reviews[keyForScenario(load.repositoryAddress, scenario)];
    final AgentFindings findings = findAgentFindings(load.findings, scenario);
    if (review?.isApproved ?? false) {
      approved++;
    }
    if (findings.checks > 0) {
      checked++;
    }
    if (review?.importance == null) {
      importanceNotSet++;
    }
    tests += findings.tests;
  }
  return RequirementTotals(
    scenarios: load.scenarios.length,
    approved: approved,
    checked: checked,
    tests: tests,
    importanceNotSet: importanceNotSet,
  );
}

class RequirementList extends StatelessWidget {
  const RequirementList({
    required this.load,
    required this.reviews,
    required this.filters,
    required this.openKeys,
    required this.onToggle,
    required this.actions,
    super.key,
  });

  final LoadedRequirements load;
  final List<RequirementReview> reviews;
  final RequirementFilters filters;
  final Set<RequirementKey> openKeys;
  final ValueChanged<RequirementKey> onToggle;
  final RequirementRowActions actions;

  @override
  Widget build(BuildContext context) {
    final Map<RequirementKey, RequirementReview> reviewIndex = indexReviews(
      reviews,
    );
    final RequirementTotals totals = countRequirementTotals(
      load: load,
      reviews: reviewIndex,
    );
    final List<Widget> rows = <Widget>[];
    String? lastGroup;
    for (final RequirementScenario scenario in load.scenarios) {
      final RequirementKey key = keyForScenario(
        load.repositoryAddress,
        scenario,
      );
      final RequirementReview? review = reviewIndex[key];
      final AgentFindings findings = findAgentFindings(
        load.findings,
        scenario,
      );
      final bool isShown = filters.matches(
        scenario: scenario,
        review: review,
        findings: findings,
      );
      if (!isShown) {
        continue;
      }
      final String rule = scenario.rule.isEmpty ? _noRuleText : scenario.rule;
      final String group = '${scenario.feature}$_groupSeparator$rule';
      if (group != lastGroup) {
        rows.add(_buildGroupHeading(context, group));
        lastGroup = group;
      }
      rows.add(
        RequirementRow(
          scenario: scenario,
          requirementKey: key,
          review: review,
          findings: findings,
          isOpen: openKeys.contains(key),
          onToggle: () => onToggle(key),
          actions: actions,
        ),
      );
    }

    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: <Widget>[
        Text(_describeTotals(totals), style: context.textStyles.smallMuted),
        const SizedBox(height: AppSpacing.space3),
        DecoratedBox(
          decoration: BoxDecoration(
            color: context.colors.raised,
            borderRadius: BorderRadius.circular(AppRadii.panel),
            border: Border.all(color: context.colors.line),
          ),
          child: rows.isEmpty
              ? Padding(
                  padding: const EdgeInsets.all(AppSpacing.space5),
                  child: Text(
                    _noMatchText,
                    style: context.textStyles.bodyMuted,
                  ),
                )
              : Column(
                  crossAxisAlignment: CrossAxisAlignment.stretch,
                  children: rows,
                ),
        ),
      ],
    );
  }

  Widget _buildGroupHeading(BuildContext context, String group) {
    return Padding(
      padding: const EdgeInsets.fromLTRB(
        AppSpacing.space4,
        AppSpacing.space4,
        AppSpacing.space4,
        AppSpacing.space2,
      ),
      child: Text(group, style: context.textStyles.smallMuted),
    );
  }

  String _describeTotals(RequirementTotals totals) {
    return '${totals.scenarios} scenarios · ${totals.approved} approved · '
        '${totals.checked} checked by agent · ${totals.tests} tests · '
        '${totals.importanceNotSet} without importance';
  }
}
