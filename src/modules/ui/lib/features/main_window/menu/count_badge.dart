import 'package:agent_orchestration/shared/theme/app_spacing.dart';
import 'package:agent_orchestration/shared/theme/app_typography.dart';
import 'package:agent_orchestration/shared/theme/theme_context.dart';
import 'package:flutter/widgets.dart';

const double _badgeExtent = AppSpacing.space4 + AppSpacing.space1;

class CountBadge extends StatelessWidget {
  CountBadge(this.count, {super.key}) {
    if (count < 1) {
      throw ArgumentError.value(count, 'count', 'Badges count from one');
    }
  }

  final int count;

  @override
  Widget build(BuildContext context) {
    return Container(
      constraints: const BoxConstraints(
        minWidth: _badgeExtent,
        minHeight: _badgeExtent,
      ),
      padding: const EdgeInsets.symmetric(horizontal: AppSpacing.space1),
      decoration: BoxDecoration(
        color: context.colors.attention,
        borderRadius: BorderRadius.circular(AppRadii.pill),
      ),
      child: Center(
        widthFactor: 1,
        heightFactor: 1,
        child: Text(
          '$count',
          style: TextStyle(
            color: context.colors.paper,
            fontSize: AppFontSizes.caption,
            fontWeight: AppFontWeights.bold,
            height: 1,
            fontFeatures: const <FontFeature>[FontFeature.tabularFigures()],
          ),
        ),
      ),
    );
  }
}
