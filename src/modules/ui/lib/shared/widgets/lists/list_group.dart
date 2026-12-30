import 'package:agent_orchestration/shared/theme/app_spacing.dart';
import 'package:agent_orchestration/shared/theme/theme_context.dart';
import 'package:flutter/material.dart';

class ListGroup extends StatelessWidget {
  const ListGroup({
    required this.label,
    required this.count,
    required this.list,
    super.key,
  });

  final String label;
  final int count;
  final Widget list;

  @override
  Widget build(BuildContext context) {
    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: <Widget>[
        const SizedBox(height: AppSpacing.space3),
        Semantics(
          header: true,
          child: Row(
            crossAxisAlignment: CrossAxisAlignment.baseline,
            textBaseline: TextBaseline.alphabetic,
            spacing: AppSpacing.space2,
            children: <Widget>[
              Flexible(child: Text(label, style: context.textStyles.bodyBold)),
              Text('$count', style: context.textStyles.bodyMuted),
            ],
          ),
        ),
        const SizedBox(height: AppSpacing.space2),
        list,
      ],
    );
  }
}
