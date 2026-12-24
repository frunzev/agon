import 'package:flutter/widgets.dart';

import 'package:agent_orchestration/icons/app_icon.dart';
import 'package:agent_orchestration/icons/app_icon_kind.dart';
import 'package:agent_orchestration/presentation/time_phrases.dart';
import 'package:agent_orchestration/theme/app_spacing.dart';
import 'package:agent_orchestration/theme/theme_context.dart';

class LostLinkNote extends StatelessWidget {
  const LostLinkNote({required this.linkLostAt, super.key});

  final DateTime linkLostAt;

  @override
  Widget build(BuildContext context) {
    return Padding(
      padding: const EdgeInsets.symmetric(
        horizontal: AppSpacing.space2,
        vertical: AppSpacing.space1,
      ),
      child: Row(
        spacing: AppSpacing.space2,
        children: <Widget>[
          AppIcon(
            AppIconKind.retry,
            size: AppIconSize.small,
            color: context.colors.inkMuted,
          ),
          Expanded(
            child: Text(
              'Lost the direct link at ${formatClockTime(linkLostAt)}. '
              'Trying the relay. The agent keeps working, and your messages '
              'wait here.',
              style: context.textStyles.smallMuted,
            ),
          ),
        ],
      ),
    );
  }
}
