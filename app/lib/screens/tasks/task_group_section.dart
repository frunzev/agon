import 'package:flutter/material.dart';

import 'package:agent_orchestration/theme/app_spacing.dart';
import 'package:agent_orchestration/theme/theme_context.dart';
import 'package:agent_orchestration/widgets/lists/list_panel.dart';

class TaskGroupSection extends StatelessWidget {
  const TaskGroupSection({required this.label, required this.rows, super.key});

  final String label;
  final List<Widget> rows;

  @override
  Widget build(BuildContext context) {
    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: <Widget>[
        const SizedBox(height: AppSpacing.space3),
        Semantics(
          header: true,
          child: Text.rich(
            TextSpan(
              text: '$label  ',
              children: <InlineSpan>[
                TextSpan(
                  text: '${rows.length}',
                  style: context.textStyles.bodyMuted,
                ),
              ],
            ),
            style: context.textStyles.bodyBold,
          ),
        ),
        const SizedBox(height: AppSpacing.space2),
        ListPanel(
          child: Column(
            crossAxisAlignment: CrossAxisAlignment.stretch,
            children: _separateRows(context),
          ),
        ),
      ],
    );
  }

  List<Widget> _separateRows(BuildContext context) {
    final List<Widget> separated = <Widget>[];
    for (final Widget row in rows) {
      if (separated.isNotEmpty) {
        separated.add(
          Divider(
            height: AppBorders.thin,
            thickness: AppBorders.thin,
            color: context.colors.line,
          ),
        );
      }
      separated.add(row);
    }
    return separated;
  }
}
