import 'package:agent_orchestration/features/projects/review_requirements/requirement_scenarios.dart';
import 'package:agent_orchestration/shared/data/models/requirement_review.dart';
import 'package:agent_orchestration/shared/icons/app_icon_kind.dart';
import 'package:agent_orchestration/shared/widgets/status_label.dart';

const String approvedText = 'Approved';
const String notApprovedText = 'Not approved';
const String _notCheckedText = 'not checked';

String describeScenarioCounts({
  required int scenarioCount,
  required int notApprovedCount,
}) {
  final String scenarios = scenarioCount == 1
      ? '1 scenario'
      : '$scenarioCount scenarios';
  return '$scenarios · $notApprovedCount not approved';
}

String describeFindings(AgentFindings findings) {
  final String tests = describeTests(findings.tests);
  final String checks = describeChecks(findings.checks);
  return '$tests · $checks';
}

String describeTests(int count) {
  return count == 1 ? '1 test' : '$count tests';
}

String describeChecks(int count) {
  return switch (count) {
    0 => _notCheckedText,
    1 => 'checked once',
    2 => 'checked twice',
    _ => 'checked $count times',
  };
}

String labelImportance(RequirementImportance importance) {
  return switch (importance) {
    RequirementImportance.high => 'High',
    RequirementImportance.medium => 'Medium',
    RequirementImportance.low => 'Low',
  };
}

StatusLabel buildApprovalLabel(RequirementReview? review) {
  final bool isApproved = review?.isApproved ?? false;
  if (isApproved) {
    return const StatusLabel(
      text: approvedText,
      tone: StatusTone.muted,
      icon: AppIconKind.check,
    );
  }
  return const StatusLabel(
    text: notApprovedText,
    tone: StatusTone.attention,
    icon: AppIconKind.clock,
  );
}
