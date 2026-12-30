import 'package:agent_orchestration/shared/icons/app_icon.dart';
import 'package:agent_orchestration/shared/icons/app_icon_kind.dart';
import 'package:agent_orchestration/shared/theme/app_colors.dart';
import 'package:agent_orchestration/shared/theme/app_spacing.dart';
import 'package:agent_orchestration/shared/theme/theme_context.dart';
import 'package:agent_orchestration/shared/widgets/gaps.dart';
import 'package:flutter/widgets.dart';

enum BannerTone {
  neutral,
  attention,
  danger;

  Color accentIn(AppColors colors) {
    return switch (this) {
      BannerTone.neutral => colors.inkMuted,
      BannerTone.attention => colors.attention,
      BannerTone.danger => colors.danger,
    };
  }

  Color tintIn(AppColors colors) {
    return switch (this) {
      BannerTone.neutral => colors.sunken,
      BannerTone.attention => colors.attentionTint,
      BannerTone.danger => colors.dangerTint,
    };
  }
}

class NoticeBanner extends StatelessWidget {
  const NoticeBanner({
    required this.tone,
    required this.icon,
    required this.title,
    super.key,
    this.body = const <Widget>[],
    this.actions = const <Widget>[],
  });

  final BannerTone tone;
  final AppIconKind icon;
  final String title;
  final List<Widget> body;
  final List<Widget> actions;

  @override
  Widget build(BuildContext context) {
    final List<Widget> content = <Widget>[
      Text(title, style: context.textStyles.bodyBold),
      ...body,
    ];

    return Semantics(
      liveRegion: true,
      child: Container(
        padding: const EdgeInsets.all(AppSpacing.space4),
        decoration: BoxDecoration(
          color: tone.tintIn(context.colors),
          border: Border.all(color: context.colors.line),
          borderRadius: BorderRadius.circular(AppRadii.panel),
        ),
        child: Row(
          crossAxisAlignment: CrossAxisAlignment.start,
          children: <Widget>[
            AppIcon(icon, color: tone.accentIn(context.colors)),
            const SizedBox(width: AppSpacing.space3),
            Expanded(
              child: Column(
                crossAxisAlignment: CrossAxisAlignment.start,
                children: <Widget>[
                  ...spaceVertically(content, AppSpacing.space1),
                  if (actions.isNotEmpty)
                    Padding(
                      padding: const EdgeInsets.only(top: AppSpacing.space3),
                      child: Wrap(
                        spacing: AppSpacing.space2,
                        runSpacing: AppSpacing.space2,
                        children: actions,
                      ),
                    ),
                ],
              ),
            ),
          ],
        ),
      ),
    );
  }
}
