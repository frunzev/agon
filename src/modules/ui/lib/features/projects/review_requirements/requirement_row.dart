import 'package:agent_orchestration/features/projects/review_requirements/requirement_detail.dart';
import 'package:agent_orchestration/features/projects/review_requirements/requirement_scenarios.dart';
import 'package:agent_orchestration/features/projects/review_requirements/requirement_text.dart';
import 'package:agent_orchestration/shared/data/models/requirement_review.dart';
import 'package:agent_orchestration/shared/theme/layout_size.dart';
import 'package:agent_orchestration/shared/widgets/lists/list_column.dart';
import 'package:agent_orchestration/shared/widgets/lists/list_row_data.dart';
import 'package:agent_orchestration/shared/widgets/lists/list_row_main.dart';
import 'package:agent_orchestration/shared/widgets/lists/list_table.dart';
import 'package:agent_orchestration/shared/widgets/lists/row_divider.dart';
import 'package:agent_orchestration/shared/widgets/lists/stacked_list_row.dart';
import 'package:flutter/material.dart';

final List<ListColumn> _columns = buildStandardColumns(const <String>[
  'Scenario',
  'Importance',
  'Tests',
  'Approval',
]);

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

  @override
  Widget build(BuildContext context) {
    final bool isCompact = LayoutSize.of(context).isCompact;
    final RequirementImportance? importance = review?.importance;
    final ListRowData line = ListRowData(
      main: ListRowMain(title: scenario.title),
      meta: <Widget>[
        if (importance != null)
          Text(labelImportance(importance))
        else if (!isCompact)
          const SizedBox.shrink(),
        Text(describeFindings(findings)),
      ],
      end: buildApprovalLabel(review),
      onTap: onToggle,
    );

    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: <Widget>[
        if (isCompact)
          StackedListRow(row: line)
        else
          ListTable(
            columns: _columns,
            rows: <ListRowData>[line],
            heading: ListHeading.hidden,
          ),
        if (isOpen) ...<Widget>[
          const RowDivider(),
          RequirementDetail(
            scenario: scenario,
            choice: RequirementReviewChoice.from(review, key: requirementKey),
            actions: actions,
          ),
        ],
      ],
    );
  }
}
