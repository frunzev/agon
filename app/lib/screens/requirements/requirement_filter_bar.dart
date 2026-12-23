import 'package:flutter/material.dart';

import 'package:agent_orchestration/screens/requirements/requirement_filters.dart';
import 'package:agent_orchestration/theme/app_spacing.dart';
import 'package:agent_orchestration/theme/app_typography.dart';
import 'package:agent_orchestration/widgets/forms/select_entry.dart';
import 'package:agent_orchestration/widgets/forms/select_field.dart';

const String _searchHint = 'Search scenarios and steps';
const String _allFeaturesLabel = 'All features';

class RequirementFilterBar extends StatelessWidget {
  const RequirementFilterBar({
    required this.features,
    required this.filters,
    required this.onChanged,
    super.key,
  });

  final List<String> features;
  final RequirementFilters filters;
  final ValueChanged<RequirementFilters> onChanged;

  @override
  Widget build(BuildContext context) {
    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: <Widget>[
        TextFormField(
          initialValue: filters.search,
          style: AppTextStyles.body,
          decoration: const InputDecoration(hintText: _searchHint),
          onChanged: (String search) =>
              onChanged(filters.copyWith(search: search)),
        ),
        const SizedBox(height: AppSpacing.space2),
        Row(
          spacing: AppSpacing.space2,
          children: <Widget>[
            Expanded(child: _buildFeatureFilter()),
            Expanded(child: _buildApprovalFilter()),
            Expanded(child: _buildImportanceFilter()),
            Expanded(child: _buildCheckFilter()),
          ],
        ),
      ],
    );
  }

  Widget _buildFeatureFilter() {
    return SelectField<String?>(
      value: filters.feature,
      entries: <SelectEntry<String?>>[
        const SelectOption<String?>(value: null, label: _allFeaturesLabel),
        for (final String feature in features)
          SelectOption<String?>(value: feature, label: feature),
      ],
      onChanged: (String? feature) => onChanged(filters.withFeature(feature)),
    );
  }

  Widget _buildApprovalFilter() {
    return SelectField<ApprovalFilter>(
      value: filters.approval,
      entries: <SelectEntry<ApprovalFilter>>[
        for (final ApprovalFilter choice in ApprovalFilter.values)
          SelectOption<ApprovalFilter>(value: choice, label: choice.label),
      ],
      onChanged: (ApprovalFilter approval) =>
          onChanged(filters.copyWith(approval: approval)),
    );
  }

  Widget _buildImportanceFilter() {
    return SelectField<ImportanceFilter>(
      value: filters.importance,
      entries: <SelectEntry<ImportanceFilter>>[
        for (final ImportanceFilter choice in ImportanceFilter.values)
          SelectOption<ImportanceFilter>(value: choice, label: choice.label),
      ],
      onChanged: (ImportanceFilter importance) =>
          onChanged(filters.copyWith(importance: importance)),
    );
  }

  Widget _buildCheckFilter() {
    return SelectField<CheckFilter>(
      value: filters.check,
      entries: <SelectEntry<CheckFilter>>[
        for (final CheckFilter choice in CheckFilter.values)
          SelectOption<CheckFilter>(value: choice, label: choice.label),
      ],
      onChanged: (CheckFilter check) =>
          onChanged(filters.copyWith(check: check)),
    );
  }
}
