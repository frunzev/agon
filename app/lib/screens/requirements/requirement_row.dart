import 'dart:async';

import 'package:flutter/material.dart';

import 'package:agent_orchestration/data/models/requirement_review.dart';
import 'package:agent_orchestration/screens/requirements/requirement_scenarios.dart';
import 'package:agent_orchestration/theme/app_colors.dart';
import 'package:agent_orchestration/theme/app_spacing.dart';
import 'package:agent_orchestration/theme/app_typography.dart';
import 'package:agent_orchestration/theme/theme_context.dart';
import 'package:agent_orchestration/widgets/app_button.dart';
import 'package:agent_orchestration/widgets/clickable.dart';

const double _dotSize = 8;
const String _approveLabel = 'Approve';
const String _unapproveLabel = 'Unapprove';
const String _askAgentLabel = 'Ask agent';
const String _deleteLabel = 'Delete';
const String _approvedText = 'approved';
const String _pendingText = 'not approved';

typedef ReviewChange = Future<void> Function(RequirementReviewChoice choice);
typedef ScenarioRequest = Future<void> Function(RequirementScenario scenario);

final class RequirementRowActions {
  const RequirementRowActions({
    required this.onReviewChanged,
    required this.onAskAgent,
    required this.onDelete,
  });

  final ReviewChange onReviewChanged;
  final ScenarioRequest onAskAgent;
  final ScenarioRequest onDelete;
}

String describeTests(int count) {
  return count == 1 ? '1 test' : '$count tests';
}

String describeChecks(int count) {
  return count == 0 ? 'not checked' : 'checked ×$count';
}

Color _importanceColor(RequirementImportance? importance, AppColors colors) {
  switch (importance) {
    case RequirementImportance.high:
      return colors.danger;
    case RequirementImportance.medium:
      return colors.attention;
    case RequirementImportance.low:
      return colors.action;
    case null:
      return colors.lineStrong;
  }
}

class RequirementRow extends StatelessWidget {
  const RequirementRow({
    required this.scenario,
    required this.requirementKey,
    required this.review,
    required this.findings,
    required this.isOpen,
    required this.onToggle,
    required this.actions,
    super.key,
  });

  final RequirementScenario scenario;
  final RequirementKey requirementKey;
  final RequirementReview? review;
  final AgentFindings findings;
  final bool isOpen;
  final VoidCallback onToggle;
  final RequirementRowActions actions;

  RequirementReviewChoice get _choice {
    return RequirementReviewChoice.from(review, key: requirementKey);
  }

  @override
  Widget build(BuildContext context) {
    return DecoratedBox(
      decoration: BoxDecoration(
        border: Border(top: BorderSide(color: context.colors.line)),
      ),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: <Widget>[
          Clickable(onTap: onToggle, child: _buildLine(context)),
          if (isOpen) _buildDetail(context),
        ],
      ),
    );
  }

  Widget _buildLine(BuildContext context) {
    final bool isApproved = review?.isApproved ?? false;
    return Padding(
      padding: const EdgeInsets.symmetric(
        horizontal: AppSpacing.space4,
        vertical: AppSpacing.space3,
      ),
      child: Row(
        children: <Widget>[
          Container(
            width: _dotSize,
            height: _dotSize,
            decoration: BoxDecoration(
              color: _importanceColor(review?.importance, context.colors),
              shape: BoxShape.circle,
            ),
          ),
          const SizedBox(width: AppSpacing.space3),
          Expanded(
            child: Text.rich(
              TextSpan(
                text: scenario.keyword,
                style: context.textStyles.smallMuted,
                children: <InlineSpan>[
                  TextSpan(
                    text: ' ${scenario.title}',
                    style: context.textStyles.body,
                  ),
                ],
              ),
              overflow: TextOverflow.ellipsis,
            ),
          ),
          const SizedBox(width: AppSpacing.space3),
          Expanded(
            child: Wrap(
              alignment: WrapAlignment.end,
              spacing: AppSpacing.space3,
              children: <Widget>[
                Text(
                  describeTests(findings.tests),
                  style: context.textStyles.smallMuted,
                ),
                Text(
                  describeChecks(findings.checks),
                  style: context.textStyles.smallMuted,
                ),
                Text(
                  isApproved ? _approvedText : _pendingText,
                  style: isApproved
                      ? context.textStyles.small.copyWith(
                          color: context.colors.action,
                        )
                      : context.textStyles.smallMuted,
                ),
              ],
            ),
          ),
        ],
      ),
    );
  }

  Widget _buildDetail(BuildContext context) {
    final RequirementReviewChoice choice = _choice;
    return Container(
      color: context.colors.sunken,
      padding: const EdgeInsets.fromLTRB(
        AppSpacing.space6,
        AppSpacing.space2,
        AppSpacing.space4,
        AppSpacing.space4,
      ),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: <Widget>[
          SelectableText(
            scenario.steps,
            style: context.textStyles.small.merge(AppTextStyles.monospace),
          ),
          const SizedBox(height: AppSpacing.space3),
          Wrap(
            spacing: AppSpacing.space2,
            runSpacing: AppSpacing.space2,
            children: <Widget>[
              for (final RequirementImportance importance
                  in RequirementImportance.values)
                _buildImportanceButton(choice, importance),
              AppButton.primary(
                label: choice.approved ? _unapproveLabel : _approveLabel,
                onPressed: () => unawaited(
                  actions.onReviewChanged(
                    choice.withApproval(approved: !choice.approved),
                  ),
                ),
              ),
              AppButton.secondary(
                label: _askAgentLabel,
                onPressed: () => unawaited(actions.onAskAgent(scenario)),
              ),
              AppButton.danger(
                label: _deleteLabel,
                onPressed: () => unawaited(actions.onDelete(scenario)),
              ),
            ],
          ),
        ],
      ),
    );
  }

  Widget _buildImportanceButton(
    RequirementReviewChoice choice,
    RequirementImportance importance,
  ) {
    final String label =
        importance.name[0].toUpperCase() + importance.name.substring(1);
    void onPressed() {
      unawaited(actions.onReviewChanged(choice.withImportance(importance)));
    }

    if (choice.importance == importance) {
      return AppButton.primary(label: label, onPressed: onPressed);
    }
    return AppButton.secondary(label: label, onPressed: onPressed);
  }
}
