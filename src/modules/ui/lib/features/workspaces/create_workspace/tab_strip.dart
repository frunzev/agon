import 'package:agent_orchestration/shared/theme/app_colors.dart';
import 'package:agent_orchestration/shared/theme/app_spacing.dart';
import 'package:agent_orchestration/shared/theme/layout_density.dart';
import 'package:agent_orchestration/shared/theme/theme_context.dart';
import 'package:agent_orchestration/shared/widgets/gaps.dart';
import 'package:agent_orchestration/shared/widgets/selection.dart';
import 'package:flutter/material.dart';

class TabStrip extends StatelessWidget {
  const TabStrip({
    required this.labels,
    required this.selectedIndex,
    required this.onSelected,
    super.key,
  });

  final List<String> labels;
  final int selectedIndex;
  final ValueChanged<int> onSelected;

  @override
  Widget build(BuildContext context) {
    final Widget tabs = SingleChildScrollView(
      scrollDirection: Axis.horizontal,
      child: Row(
        children: spaceHorizontally(<Widget>[
          for (int index = 0; index < labels.length; index += 1)
            _TabButton(
              label: labels[index],
              selection: index == selectedIndex
                  ? Selection.selected
                  : Selection.unselected,
              onPressed: () => onSelected(index),
            ),
        ], AppSpacing.space5),
      ),
    );

    return Stack(
      children: <Widget>[
        tabs,
        Positioned(
          left: 0,
          right: 0,
          bottom: 0,
          child: ColoredBox(
            color: context.colors.line,
            child: const SizedBox(height: AppBorders.thin),
          ),
        ),
      ],
    );
  }
}

class _TabButton extends StatelessWidget {
  const _TabButton({
    required this.label,
    required this.selection,
    required this.onPressed,
  });

  final String label;
  final Selection selection;
  final VoidCallback onPressed;

  @override
  Widget build(BuildContext context) {
    final LayoutDensity layoutDensity = LayoutDensity.of(context);
    final double controlHeight = AppSizes.controlHeightFor(layoutDensity);

    final bool isSelected = selection.isSelected;

    return Semantics(
      selected: isSelected,
      button: true,
      child: DecoratedBox(
        decoration: BoxDecoration(
          border: Border(
            bottom: BorderSide(
              color: isSelected
                  ? context.colors.action
                  : AppColors.transparent,
              width: AppBorders.selected,
            ),
          ),
        ),
        child: TextButton(
          onPressed: onPressed,
          style: _buildTabStyle(context, controlHeight),
          child: Text(label),
        ),
      ),
    );
  }

  ButtonStyle _buildTabStyle(BuildContext context, double minimumHeight) {
    final AppColors colors = context.colors;
    final TextStyle labelStyle = DefaultTextStyle.of(context).style
        .merge(context.textStyles.bodyBold);

    return ButtonStyle(
      padding: const WidgetStatePropertyAll<EdgeInsets>(EdgeInsets.zero),
      minimumSize: WidgetStatePropertyAll<Size>(Size(0, minimumHeight)),
      tapTargetSize: MaterialTapTargetSize.shrinkWrap,
      mouseCursor: WidgetStateMouseCursor.clickable,
      overlayColor: WidgetStateProperty<Color>.fromMap(
        <WidgetStatesConstraint, Color>{
          WidgetState.focused: colors.pointedFill,
          WidgetState.any: AppColors.transparent,
        },
      ),
      foregroundColor: WidgetStateProperty<Color>.fromMap(
        <WidgetStatesConstraint, Color>{
          WidgetState.hovered: colors.ink,
          WidgetState.any: selection.isSelected ? colors.ink : colors.inkMuted,
        },
      ),
      textStyle: WidgetStatePropertyAll<TextStyle>(labelStyle),
    );
  }
}
