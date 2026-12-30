import 'package:agent_orchestration/shared/icons/app_icon.dart';
import 'package:agent_orchestration/shared/icons/app_icon_kind.dart';
import 'package:agent_orchestration/shared/theme/app_spacing.dart';
import 'package:agent_orchestration/shared/theme/theme_context.dart';
import 'package:flutter/widgets.dart';

class MessageBoxNote extends StatelessWidget {
  const MessageBoxNote({required this.icon, required this.text, super.key});

  final AppIconKind icon;
  final String text;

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
          AppIcon(icon, color: context.colors.inkMuted),
          Expanded(child: Text(text, style: context.textStyles.smallMuted)),
        ],
      ),
    );
  }
}
