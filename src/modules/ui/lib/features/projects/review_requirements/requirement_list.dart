import 'package:agent_orchestration/features/projects/review_requirements/requirement_detail.dart';
import 'package:agent_orchestration/features/projects/review_requirements/requirement_filters.dart';
import 'package:agent_orchestration/features/projects/review_requirements/requirement_groups.dart';
import 'package:agent_orchestration/features/projects/review_requirements/requirement_row.dart';
import 'package:agent_orchestration/features/projects/review_requirements/requirement_scenarios.dart';
import 'package:agent_orchestration/features/projects/review_requirements/requirements_source.dart';
import 'package:agent_orchestration/shared/data/models/requirement_review.dart';
import 'package:agent_orchestration/shared/theme/app_spacing.dart';
import 'package:agent_orchestration/shared/theme/theme_context.dart';
import 'package:agent_orchestration/shared/widgets/lists/list_group.dart';
import 'package:agent_orchestration/shared/widgets/lists/list_panel.dart';
import 'package:agent_orchestration/shared/widgets/lists/row_divider.dart';
import 'package:flutter/material.dart';

const String _noMatchText = 'No scenario matches these filters.';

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
  final ReviewsByRequirement reviews;
  final RequirementFilters filters;
  final Set<RequirementKey> openKeys;
  final ValueChanged<RequirementKey> onToggle;
  final RequirementRowActions actions;

  @override
  Widget build(BuildContext context) {
    final List<RequirementGroup> groups = groupMatchingRequirements(
      load: load,
      reviews: reviews,
      filters: filters,
    );
    if (groups.isEmpty) {
      return Text(_noMatchText, style: context.textStyles.bodyMuted);
    }

    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      spacing: AppSpacing.space3,
      children: <Widget>[
        for (final RequirementGroup group in groups)
          ListGroup(
            label: group.title,
            count: group.scenarios.length,
            list: ListPanel(child: _buildRows(group.scenarios)),
          ),
      ],
    );
  }

  Widget _buildRows(List<RequirementScenario> scenarios) {
    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: <Widget>[
        for (int i = 0; i < scenarios.length; i += 1) ...<Widget>[
          if (i > 0 && !_isOpen(scenarios[i - 1])) const RowDivider(),
          _buildRow(scenarios[i]),
        ],
      ],
    );
  }

  RequirementKey _findKey(RequirementScenario scenario) {
    return keyForScenario(load.repositoryAddress, scenario);
  }

  bool _isOpen(RequirementScenario scenario) {
    return openKeys.contains(_findKey(scenario));
  }

  Widget _buildRow(RequirementScenario scenario) {
    final RequirementKey key = _findKey(scenario);
    return RequirementRow(
      scenario: scenario,
      requirementKey: key,
      review: reviews[key],
      findings: findAgentFindings(load.findings, scenario),
      isOpen: _isOpen(scenario),
      onToggle: () => onToggle(key),
      actions: actions,
    );
  }
}
