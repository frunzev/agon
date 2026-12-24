import 'package:flutter/material.dart';

import 'package:agent_orchestration/theme/app_spacing.dart';
import 'package:agent_orchestration/theme/theme_context.dart';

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
          child: Text.rich(
            TextSpan(
              text: '$label  ',
              children: <InlineSpan>[
                TextSpan(text: '$count', style: context.textStyles.bodyMuted),
              ],
            ),
            style: context.textStyles.bodyBold,
          ),
        ),
        const SizedBox(height: AppSpacing.space2),
        list,
      ],
    );
  }
}
