import 'package:agent_orchestration/features/agents/api.dart';
import 'package:agent_orchestration/shared/icons/app_icon.dart';
import 'package:agent_orchestration/shared/icons/app_icon_kind.dart';
import 'package:agent_orchestration/shared/theme/app_spacing.dart';
import 'package:agent_orchestration/shared/theme/field_padding.dart';
import 'package:agent_orchestration/shared/theme/layout_density.dart';
import 'package:agent_orchestration/shared/theme/theme_context.dart';
import 'package:agent_orchestration/shared/widgets/app_icon_button.dart';
import 'package:flutter/widgets.dart';

const String showAllTasksLabel = 'Show all tasks';
const double _iconInset = AppBorders.thin + AppSpacing.space3;

class AgonTaskSearchBar extends StatelessWidget {
  const AgonTaskSearchBar({
    required this.words,
    required this.onClosed,
    super.key,
  });

  final String words;
  final VoidCallback onClosed;

  @override
  Widget build(BuildContext context) {
    final LayoutDensity layoutDensity = LayoutDensity.of(context);
    final double fieldHeight = fieldHeightFor(layoutDensity);

    return Row(
      spacing: AppSpacing.space2,
      children: <Widget>[
        Flexible(
          child: ConstrainedBox(
            constraints: const BoxConstraints(
              maxWidth: AppSizes.searchMaximumWidth,
            ),
            child: _buildField(context, layoutDensity),
          ),
        ),
        SizedBox(
          height: fieldHeight,
          child: AppIconButton.secondary(
            label: showAllTasksLabel,
            icon: AppIconKind.close,
            onPressed: onClosed,
          ),
        ),
      ],
    );
  }

  Widget _buildField(BuildContext context, LayoutDensity layoutDensity) {
    final double iconEnd = _iconInset + AppSizes.iconFor(layoutDensity);

    return Container(
      constraints: BoxConstraints(minHeight: fieldHeightFor(layoutDensity)),
      padding: const EdgeInsets.symmetric(horizontal: AppSpacing.space3),
      decoration: BoxDecoration(
        color: context.colors.fieldFill,
        border: Border.all(color: context.colors.action),
        borderRadius: BorderRadius.circular(AppRadii.control),
      ),
      child: DefaultTextStyle.merge(
        style: context.textStyles.body,
        child: Row(
          children: <Widget>[
            AppIcon(AppIconKind.search, color: context.colors.inkMuted),
            SizedBox(width: searchWordsInset - iconEnd),
            Expanded(child: TypedText(words)),
          ],
        ),
      ),
    );
  }
}
