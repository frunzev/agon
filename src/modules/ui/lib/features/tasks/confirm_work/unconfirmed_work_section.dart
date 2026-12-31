import 'dart:async';

import 'package:agent_orchestration/features/tasks/confirm_work/unconfirmed_item_review.dart';
import 'package:agent_orchestration/features/tasks/confirm_work/unconfirmed_text.dart';
import 'package:agent_orchestration/shared/data/models/unconfirmed_item.dart';
import 'package:agent_orchestration/shared/data/repository/unconfirmed_work_repository.dart';
import 'package:agent_orchestration/shared/widgets/lists/item_action.dart';
import 'package:agent_orchestration/shared/widgets/lists/list_column.dart';
import 'package:agent_orchestration/shared/widgets/lists/list_row_data.dart';
import 'package:agent_orchestration/shared/widgets/lists/list_row_main.dart';
import 'package:agent_orchestration/shared/widgets/lists/responsive_list.dart';
import 'package:agent_orchestration/shared/widgets/lists/row_lead.dart';
import 'package:agent_orchestration/shared/widgets/page_section.dart';
import 'package:flutter/widgets.dart';

const List<String> _columnLabels = <String>['Name', 'Kind', 'State', ''];
const String _reviewLabel = 'Review';

List<Widget> buildUnconfirmedSections({
  required List<UnconfirmedItem> items,
  required UnconfirmedWorkRepository repository,
}) {
  final List<UnconfirmedItem> open = <UnconfirmedItem>[
    for (final UnconfirmedItem item in items)
      if (!item.isFinished) item,
  ];
  final List<UnconfirmedItem> finished = <UnconfirmedItem>[
    for (final UnconfirmedItem item in items)
      if (item.isFinished) item,
  ];
  return <Widget>[
    if (open.isNotEmpty)
      UnconfirmedWorkSection(
        title: unconfirmedSectionTitle,
        explanation: unconfirmedExplanation,
        items: open,
        repository: repository,
      ),
    if (finished.isNotEmpty)
      UnconfirmedWorkSection(
        title: finishedSectionTitle,
        explanation: finishedExplanation,
        items: finished,
        repository: repository,
      ),
  ];
}

class UnconfirmedWorkSection extends StatelessWidget {
  const UnconfirmedWorkSection({
    required this.title,
    required this.explanation,
    required this.items,
    required this.repository,
    super.key,
  });

  final String title;
  final String explanation;
  final List<UnconfirmedItem> items;
  final UnconfirmedWorkRepository repository;

  @override
  Widget build(BuildContext context) {
    return PageSection(
      title: title,
      children: <Widget>[
        Text(explanation),
        ResponsiveList(
          columns: buildStandardColumns(_columnLabels),
          rows: <ListRowData>[
            for (final UnconfirmedItem item in items) _buildRow(context, item),
          ],
        ),
      ],
    );
  }

  ListRowData _buildRow(BuildContext context, UnconfirmedItem item) {
    final ItemAction review = ItemAction(
      label: _reviewLabel,
      onSelected: () => unawaited(
        reviewUnconfirmedItem(
          context: context,
          item: item,
          repository: repository,
        ),
      ),
    );

    return ListRowData(
      key: ValueKey<(UnconfirmedKind, String)>((item.kind, item.itemId)),
      lead: RowLead(
        icon: chooseUnconfirmedIcon(item.kind),
        tone: RowLeadTone.attention,
      ),
      main: ListRowMain(title: item.name),
      meta: <Widget>[
        Text(labelUnconfirmedKind(item.kind)),
        Text(labelUnconfirmedState(item)),
      ],
      end: const RowAction(label: _reviewLabel),
      onTap: review.onSelected,
      menuActions: <ItemAction>[review],
    );
  }
}
