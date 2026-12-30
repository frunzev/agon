import 'package:agent_orchestration/features/main_window/notices/app_notice.dart';
import 'package:agent_orchestration/shared/icons/app_icon.dart';
import 'package:agent_orchestration/shared/icons/app_icon_kind.dart';
import 'package:agent_orchestration/shared/theme/app_colors.dart';
import 'package:agent_orchestration/shared/theme/app_spacing.dart';
import 'package:agent_orchestration/shared/theme/theme_context.dart';
import 'package:agent_orchestration/shared/widgets/app_button.dart';
import 'package:agent_orchestration/shared/widgets/app_icon_button.dart';
import 'package:agent_orchestration/shared/widgets/floating_panel_decoration.dart';
import 'package:flutter/widgets.dart';

const String closeNoticeLabel = 'Close notice';

class AppNoticeCard extends StatelessWidget {
  const AppNoticeCard({
    required this.notice,
    required this.onOpened,
    required this.onClosed,
    super.key,
  });

  final AppNotice notice;
  final VoidCallback onOpened;
  final VoidCallback onClosed;

  @override
  Widget build(BuildContext context) {
    final AppColors colors = context.colors;
    return Semantics(
      liveRegion: true,
      child: Container(
        padding: const EdgeInsets.all(AppSpacing.space4),
        decoration: buildFloatingPanelDecoration(colors),
        child: Row(
          crossAxisAlignment: CrossAxisAlignment.start,
          spacing: AppSpacing.space3,
          children: <Widget>[
            AppIcon(notice.icon, color: notice.tone.accentIn(colors)),
            Expanded(child: _buildText(context)),
            AppIconButton.wideQuiet(
              label: closeNoticeLabel,
              icon: AppIconKind.close,
              onPressed: onClosed,
            ),
          ],
        ),
      ),
    );
  }

  Widget _buildText(BuildContext context) {
    return Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      spacing: AppSpacing.space1,
      children: <Widget>[
        Text(notice.title, style: context.textStyles.bodyBold),
        Text(notice.body, style: context.textStyles.body),
        const SizedBox(height: AppSpacing.space1),
        AppButton.secondary(label: notice.actionLabel, onPressed: onOpened),
      ],
    );
  }
}
