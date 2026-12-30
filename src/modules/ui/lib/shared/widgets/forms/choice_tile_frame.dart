import 'package:agent_orchestration/shared/theme/app_colors.dart';
import 'package:agent_orchestration/shared/theme/app_spacing.dart';
import 'package:agent_orchestration/shared/theme/theme_context.dart';
import 'package:flutter/material.dart';

const double _tilePadding = AppSpacing.space4 + AppBorders.thin;

BorderSide buildChosenEdge(AppColors colors) {
  return BorderSide(color: colors.action, width: AppBorders.selected);
}

BorderSide buildOpenEdge(AppColors colors) {
  return BorderSide(color: colors.lineStrong);
}

class ChoiceTileFrame extends StatelessWidget {
  const ChoiceTileFrame({
    required this.title,
    required this.detail,
    required this.mark,
    required this.isSelected,
    required this.onPressed,
    required this.below,
    super.key,
  });

  final String title;
  final String detail;
  final Widget mark;
  final bool isSelected;
  final VoidCallback onPressed;
  final List<Widget> below;

  @override
  Widget build(BuildContext context) {
    final BorderRadius corners = BorderRadius.circular(AppRadii.panel);

    return Material(
      color: isSelected ? context.colors.actionTint : AppColors.transparent,
      shape: RoundedRectangleBorder(
        borderRadius: corners,
        side: isSelected
            ? buildChosenEdge(context.colors)
            : buildOpenEdge(context.colors),
      ),
      child: InkWell(
        onTap: onPressed,
        mouseCursor: WidgetStateMouseCursor.clickable,
        borderRadius: corners,
        child: Padding(
          padding: const EdgeInsets.all(_tilePadding),
          child: Row(
            crossAxisAlignment: CrossAxisAlignment.start,
            children: <Widget>[
              mark,
              const SizedBox(width: AppSpacing.space3),
              Expanded(
                child: Column(
                  crossAxisAlignment: CrossAxisAlignment.start,
                  children: <Widget>[
                    Text(title, style: context.textStyles.bodyBold),
                    const SizedBox(height: AppSpacing.space1),
                    Text(detail, style: context.textStyles.smallMuted),
                    ...below,
                  ],
                ),
              ),
            ],
          ),
        ),
      ),
    );
  }
}
