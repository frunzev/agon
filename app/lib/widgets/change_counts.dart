import 'package:flutter/widgets.dart';

import 'package:agent_orchestration/theme/app_colors.dart';
import 'package:agent_orchestration/theme/app_spacing.dart';
import 'package:agent_orchestration/theme/app_typography.dart';
import 'package:agent_orchestration/theme/theme_context.dart';

class ChangeCounts extends StatelessWidget {
  const ChangeCounts({
    required this.addedCount,
    required this.removedCount,
    super.key,
  });

  final int addedCount;
  final int removedCount;

  @override
  Widget build(BuildContext context) {
    final AppColors colors = context.colors;
    final TextStyle style = context.textStyles.small.merge(
      AppTextStyles.monospace,
    );
    return Row(
      mainAxisSize: MainAxisSize.min,
      spacing: AppSpacing.space2,
      children: <Widget>[
        if (addedCount > 0)
          Text('+$addedCount', style: style.copyWith(color: colors.added)),
        if (removedCount > 0)
          Text('−$removedCount', style: style.copyWith(color: colors.danger)),
      ],
    );
  }
}
