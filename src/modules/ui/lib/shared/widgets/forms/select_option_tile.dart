import 'package:agent_orchestration/shared/icons/app_icon.dart';
import 'package:agent_orchestration/shared/icons/app_icon_kind.dart';
import 'package:agent_orchestration/shared/theme/app_colors.dart';
import 'package:agent_orchestration/shared/theme/app_spacing.dart';
import 'package:agent_orchestration/shared/theme/layout_density.dart';
import 'package:agent_orchestration/shared/theme/theme_context.dart';
import 'package:agent_orchestration/shared/widgets/forms/select_entry.dart';
import 'package:flutter/material.dart';

class SelectOptionTile<T> extends StatelessWidget {
  const SelectOptionTile({
    required this.option,
    required this.isSelected,
    required this.onChosen,
    super.key,
  });

  final SelectOption<T> option;
  final bool isSelected;
  final ValueChanged<SelectOption<T>> onChosen;

  @override
  Widget build(BuildContext context) {
    final AppColors colors = context.colors;
    final Widget? leading = option.leading;
    final LayoutDensity layoutDensity = LayoutDensity.of(context);
    final double minimumHeight = AppSizes.controlHeightFor(layoutDensity);
    final TextStyle labelStyle = option.isEnabled
        ? context.textStyles.body
        : context.textStyles.bodyMuted;

    return Semantics(
      button: true,
      selected: isSelected,
      enabled: option.isEnabled,
      child: InkWell(
        onTap: option.isEnabled ? () => onChosen(option) : null,
        autofocus: isSelected,
        focusColor: colors.pointedFill,
        mouseCursor: WidgetStateMouseCursor.clickable,
        borderRadius: BorderRadius.circular(AppRadii.control),
        child: ConstrainedBox(
          constraints: BoxConstraints(minHeight: minimumHeight),
          child: Padding(
            padding: const EdgeInsets.symmetric(
              horizontal: AppSpacing.space2,
              vertical: AppSpacing.space1,
            ),
            child: Row(
              children: <Widget>[
                if (leading != null)
                  DefaultTextStyle.merge(style: labelStyle, child: leading),
                if (leading != null) const SizedBox(width: AppSpacing.space3),
                Expanded(child: _buildText(context, labelStyle)),
                const SizedBox(width: AppSpacing.space3),
                if (isSelected)
                  AppIcon(AppIconKind.check, color: colors.action)
                else
                  SizedBox(width: AppSizes.iconFor(layoutDensity)),
              ],
            ),
          ),
        ),
      ),
    );
  }

  Widget _buildText(BuildContext context, TextStyle labelStyle) {
    final String? detail = option.detail;

    return Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      mainAxisSize: MainAxisSize.min,
      children: <Widget>[
        Text(option.label, style: labelStyle),
        if (detail != null)
          Text(
            detail,
            style: context.textStyles.caption.copyWith(
              color: context.colors.inkMuted,
            ),
          ),
      ],
    );
  }
}
