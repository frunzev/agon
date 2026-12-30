import 'package:agent_orchestration/features/projects/review_requirements/requirement_filters.dart';
import 'package:agent_orchestration/features/projects/review_requirements/search_field.dart';
import 'package:agent_orchestration/shared/theme/app_spacing.dart';
import 'package:agent_orchestration/shared/widgets/forms/select_entry.dart';
import 'package:agent_orchestration/shared/widgets/forms/select_field.dart';
import 'package:flutter/widgets.dart';

const String _searchHint = 'Search scenarios and steps';
const String _allFeaturesLabel = 'All features';
const double _largestRepositoryShare = 0.4;

class RequirementFilterBar extends StatelessWidget {
  const RequirementFilterBar({
    required this.repositoryChoice,
    required this.features,
    required this.filters,
    required this.onChanged,
    super.key,
  });

  final Widget? repositoryChoice;
  final List<String> features;
  final RequirementFilters filters;
  final ValueChanged<RequirementFilters> onChanged;

  @override
  Widget build(BuildContext context) {
    return LayoutBuilder(builder: _buildFilters);
  }

  Widget _buildFilters(BuildContext context, BoxConstraints limits) {
    return Wrap(
      spacing: AppSpacing.space2,
      runSpacing: AppSpacing.space2,
      crossAxisAlignment: WrapCrossAlignment.center,
      children: <Widget>[
        _buildSearchRow(
          widestRepositoryChoice: limits.maxWidth * _largestRepositoryShare,
        ),
        _buildFeatureFilter(),
        _buildApprovalFilter(),
        _buildImportanceFilter(),
        _buildCheckFilter(),
      ],
    );
  }

  Widget _buildSearchRow({required double widestRepositoryChoice}) {
    return Row(
      mainAxisSize: MainAxisSize.min,
      spacing: AppSpacing.space2,
      children: <Widget>[
        Flexible(
          child: ConstrainedBox(
            constraints: const BoxConstraints(
              maxWidth: AppSizes.searchMaximumWidth,
            ),
            child: SearchField(
              initialText: filters.search,
              hintText: _searchHint,
              onChanged: (String search) =>
                  onChanged(filters.copyWith(search: search)),
            ),
          ),
        ),
        if (repositoryChoice case final Widget choice)
          ConstrainedBox(
            constraints: BoxConstraints(maxWidth: widestRepositoryChoice),
            child: choice,
          ),
      ],
    );
  }

  Widget _buildFeatureFilter() {
    return SelectField<String?>.filter(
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
    return SelectField<ApprovalFilter>.filter(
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
    return SelectField<ImportanceFilter>.filter(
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
    return SelectField<CheckFilter>.filter(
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
