import 'dart:async';

import 'package:agent_orchestration/features/agents/api.dart';
import 'package:agent_orchestration/features/projects/review_requirements/requirement_messages.dart';
import 'package:agent_orchestration/features/projects/review_requirements/requirement_scenarios.dart';
import 'package:agent_orchestration/features/projects/review_requirements/requirement_text.dart';
import 'package:agent_orchestration/features/workflows/api.dart';
import 'package:agent_orchestration/shared/data/models/requirement_review.dart';
import 'package:agent_orchestration/shared/theme/app_spacing.dart';
import 'package:agent_orchestration/shared/widgets/app_button.dart';
import 'package:agent_orchestration/shared/widgets/code_block.dart';
import 'package:agent_orchestration/shared/widgets/forms/select_entry.dart';
import 'package:agent_orchestration/shared/widgets/forms/select_field.dart';
import 'package:flutter/material.dart';

const String _approveLabel = 'Approve';
const String _unapproveLabel = 'Unapprove';
const String _deleteLabel = 'Delete';
const String _importancePlaceholder = 'Set importance';

typedef ReviewChange = Future<void> Function(RequirementReviewChoice choice);

final class RequirementRowActions {
  const RequirementRowActions({
    required this.onReviewChanged,
    required this.onAskAgon,
  });

  final ReviewChange onReviewChanged;
  final ValueChanged<String> onAskAgon;
}

class RequirementDetail extends StatelessWidget {
  const RequirementDetail({
    required this.scenario,
    required this.choice,
    required this.actions,
    super.key,
  });

  final RequirementScenario scenario;
  final RequirementReviewChoice choice;
  final RequirementRowActions actions;

  @override
  Widget build(BuildContext context) {
    return Padding(
      padding: const EdgeInsets.fromLTRB(
        AppSpacing.space3,
        AppSpacing.space2,
        AppSpacing.space3,
        AppSpacing.space5,
      ),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        spacing: AppSpacing.space3,
        children: <Widget>[
          CodeBlock(lines: splitDocumentLines(scenario.steps)),
          Wrap(
            spacing: AppSpacing.space2,
            runSpacing: AppSpacing.space2,
            children: _buildActions(),
          ),
        ],
      ),
    );
  }

  List<Widget> _buildActions() {
    return <Widget>[
      SelectField<RequirementImportance?>.filter(
        value: choice.importance,
        placeholder: _importancePlaceholder,
        entries: <SelectEntry<RequirementImportance?>>[
          for (final RequirementImportance importance
              in RequirementImportance.values)
            SelectOption<RequirementImportance?>(
              value: importance,
              label: labelImportance(importance),
            ),
        ],
        onChanged: _changeImportance,
      ),
      if (choice.approved)
        AppButton.secondary(
          label: _unapproveLabel,
          onPressed: () => _saveChoice(choice.withApproval(approved: false)),
        )
      else
        AppButton.primary(
          label: _approveLabel,
          onPressed: () => _saveChoice(choice.withApproval(approved: true)),
        ),
      AppButton.secondary(
        label: askAgonLabel,
        onPressed: () => actions.onAskAgon(buildAskAgonMessage(scenario)),
      ),
      AppButton.secondary(
        label: _deleteLabel,
        onPressed: () =>
            actions.onAskAgon(buildDeleteRequestMessage(scenario)),
      ),
    ];
  }

  void _changeImportance(RequirementImportance? importance) {
    if (importance != null) {
      _saveChoice(choice.withImportance(importance));
    }
  }

  void _saveChoice(RequirementReviewChoice next) {
    unawaited(actions.onReviewChanged(next));
  }
}
