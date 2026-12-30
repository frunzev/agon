import 'package:agent_orchestration/shared/icons/app_icon.dart';
import 'package:agent_orchestration/shared/icons/app_icon_kind.dart';
import 'package:agent_orchestration/shared/theme/app_colors.dart';
import 'package:agent_orchestration/shared/theme/app_spacing.dart';
import 'package:agent_orchestration/shared/theme/theme_context.dart';
import 'package:flutter/widgets.dart';

class HeadedPanel extends StatelessWidget {
  const HeadedPanel({
    required this.icon,
    required this.title,
    required this.actions,
    required this.body,
    super.key,
  });

  final AppIconKind icon;
  final Widget title;
  final List<Widget> actions;
  final Widget body;

  @override
  Widget build(BuildContext context) {
    final AppColors colors = context.colors;
    return Container(
      clipBehavior: Clip.antiAlias,
      decoration: BoxDecoration(
        color: colors.raised,
        border: Border.all(color: colors.line),
        borderRadius: BorderRadius.circular(AppRadii.panel),
      ),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: <Widget>[
          DefaultTextStyle.merge(
            style: context.textStyles.small,
            child: _buildHead(colors),
          ),
          body,
        ],
      ),
    );
  }

  Widget _buildHead(AppColors colors) {
    return Container(
      constraints: const BoxConstraints(
        minHeight: AppSizes.controlHeightCompact,
      ),
      padding: const EdgeInsets.only(
        left: AppSpacing.space4,
        right: AppSpacing.space1,
      ),
      decoration: BoxDecoration(
        border: Border(bottom: BorderSide(color: colors.line)),
      ),
      child: Row(
        spacing: AppSpacing.space2,
        children: <Widget>[
          AppIcon(icon),
          Expanded(child: title),
          ...actions,
        ],
      ),
    );
  }
}
