import 'package:agent_orchestration/shared/icons/app_icon.dart';
import 'package:agent_orchestration/shared/icons/app_icon_kind.dart';
import 'package:agent_orchestration/shared/theme/app_spacing.dart';
import 'package:agent_orchestration/shared/theme/theme_context.dart';
import 'package:flutter/widgets.dart';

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
      padding: const EdgeInsets.only(bottom: AppSpacing.space2),
      child: Row(
        spacing: AppSpacing.space2,
        children: <Widget>[
          AppIcon(AppIconKind.agon, color: context.colors.action),
          Expanded(
            child: Text(
              shownActivity,
              style: context.textStyles.smallMuted,
              maxLines: 1,
              overflow: TextOverflow.ellipsis,
            ),
          ),
        ],
      ),
    );
  }
}
