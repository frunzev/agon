import 'package:flutter/widgets.dart';

import 'package:agent_orchestration/icons/app_icon.dart';
import 'package:agent_orchestration/icons/app_icon_kind.dart';
import 'package:agent_orchestration/theme/app_spacing.dart';
import 'package:agent_orchestration/theme/theme_context.dart';

class AgonActivityLine extends StatelessWidget {
  const AgonActivityLine({required this.activity, super.key});

  final String? activity;

  @override
  Widget build(BuildContext context) {
    final String? shownActivity = activity;
    if (shownActivity == null) {
      return const SizedBox.shrink();
    }

    return Padding(
      padding: const EdgeInsets.fromLTRB(
        AppSpacing.space3,
        0,
        AppSpacing.space3,
        AppSpacing.space2,
      ),
      child: Row(
        spacing: AppSpacing.space2,
        children: <Widget>[
          AppIcon(
            AppIconKind.agon,
            size: AppIconSize.small,
            color: context.colors.action,
          ),
          Expanded(
            child: Text(shownActivity, style: context.textStyles.smallMuted),
          ),
        ],
      ),
    );
  }
}
