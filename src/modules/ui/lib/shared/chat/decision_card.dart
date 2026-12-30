import 'package:agent_orchestration/shared/icons/app_icon.dart';
import 'package:agent_orchestration/shared/icons/app_icon_kind.dart';
import 'package:agent_orchestration/shared/theme/app_colors.dart';
import 'package:agent_orchestration/shared/theme/app_spacing.dart';
import 'package:agent_orchestration/shared/theme/theme_context.dart';
import 'package:flutter/widgets.dart';

class DecisionCard extends StatelessWidget {
  const DecisionCard({
    required this.icon,
    required this.title,
    required this.announcement,
    required this.content,
    required this.buttons,
    required this.note,
    super.key,
  });

  final AppIconKind icon;
  final String title;
  final String announcement;
  final Widget? content;
  final List<Widget> buttons;
  final String? note;

  @override
  Widget build(BuildContext context) {
    final AppColors colors = context.colors;
    final String? shownNote = note;
    return Semantics(
      container: true,
      liveRegion: true,
      label: announcement,
      child: Container(
        padding: const EdgeInsets.all(AppSpacing.space4),
        decoration: BoxDecoration(
          color: colors.attentionTint,
          border: Border.all(color: colors.attention),
          borderRadius: BorderRadius.circular(AppRadii.panel),
        ),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.stretch,
          spacing: AppSpacing.space3,
          children: <Widget>[
            Row(
              spacing: AppSpacing.space2,
              children: <Widget>[
                AppIcon(icon, color: colors.attention),
                Expanded(
                  child: Text(title, style: context.textStyles.bodyBold),
                ),
              ],
            ),
            ?content,
            Wrap(
              spacing: AppSpacing.space2,
              runSpacing: AppSpacing.space2,
              crossAxisAlignment: WrapCrossAlignment.center,
              children: <Widget>[
                ...buttons,
                if (shownNote != null)
                  Text(shownNote, style: context.textStyles.smallMuted),
              ],
            ),
          ],
        ),
      ),
    );
  }
}
