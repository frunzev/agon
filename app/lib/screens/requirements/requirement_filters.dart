import 'package:agent_orchestration/data/models/requirement_review.dart';
import 'package:agent_orchestration/screens/requirements/requirement_scenarios.dart';

enum ApprovalFilter {
  any('Any approval'),
  approved('Approved'),
  notApproved('Not approved');

  ApprovalFilter(this.label);

  final String label;
}

enum ImportanceFilter {
  any('Any importance'),
  high('High'),
  medium('Medium'),
  low('Low'),
  notSet('Importance not set');

  ImportanceFilter(this.label);

  final String label;
}

enum CheckFilter {
  any('Checked or not'),
  checked('Checked by agent'),
  notChecked('Not checked');

  CheckFilter(this.label);

  final String label;
}

final class RequirementFilters {
  const RequirementFilters({
    this.feature,
    this.approval = ApprovalFilter.any,
    this.importance = ImportanceFilter.any,
    this.check = CheckFilter.any,
    this.search = '',
  });

  final String? feature;
  final ApprovalFilter approval;
  final ImportanceFilter importance;
  final CheckFilter check;
  final String search;

  RequirementFilters withFeature(String? nextFeature) {
    return RequirementFilters(
      feature: nextFeature,
      approval: approval,
      importance: importance,
      check: check,
      search: search,
    );
  }

  RequirementFilters copyWith({
    ApprovalFilter? approval,
    ImportanceFilter? importance,
    CheckFilter? check,
    String? search,
  }) {
    return RequirementFilters(
      feature: feature,
      approval: approval ?? this.approval,
      importance: importance ?? this.importance,
      check: check ?? this.check,
      search: search ?? this.search,
    );
  }

  bool matches({
    required RequirementScenario scenario,
    required RequirementReview? review,
    required AgentFindings findings,
  }) {
    if (feature != null && scenario.feature != feature) {
      return false;
    }
    final bool isApproved = review?.isApproved ?? false;
    if (approval == ApprovalFilter.approved && !isApproved) {
      return false;
    }
    if (approval == ApprovalFilter.notApproved && isApproved) {
      return false;
    }
    if (!_matchesImportance(review?.importance)) {
      return false;
    }
    final bool isChecked = findings.checks > 0;
    if (check == CheckFilter.checked && !isChecked) {
      return false;
    }
    if (check == CheckFilter.notChecked && isChecked) {
      return false;
    }
    return _matchesSearch(scenario);
  }

  bool _matchesImportance(RequirementImportance? scenarioImportance) {
    switch (importance) {
      case ImportanceFilter.any:
        return true;
      case ImportanceFilter.notSet:
        return scenarioImportance == null;
      case ImportanceFilter.high:
        return scenarioImportance == RequirementImportance.high;
      case ImportanceFilter.medium:
        return scenarioImportance == RequirementImportance.medium;
      case ImportanceFilter.low:
        return scenarioImportance == RequirementImportance.low;
    }
  }

  bool _matchesSearch(RequirementScenario scenario) {
    final String wanted = search.trim().toLowerCase();
    if (wanted.isEmpty) {
      return true;
    }
    final String searchable = <String>[
      scenario.name,
      scenario.steps,
    ].join('\n').toLowerCase();
    return searchable.contains(wanted);
  }
}
