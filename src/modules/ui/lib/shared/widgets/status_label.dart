import 'package:agent_orchestration/shared/icons/app_icon.dart';
import 'package:agent_orchestration/shared/icons/app_icon_kind.dart';
import 'package:agent_orchestration/shared/theme/app_colors.dart';
import 'package:agent_orchestration/shared/theme/app_spacing.dart';
import 'package:agent_orchestration/shared/theme/app_typography.dart';
import 'package:agent_orchestration/shared/theme/theme_context.dart';
import 'package:flutter/widgets.dart';

enum StatusTone {
  normal(AppFontWeights.regular),
  muted(AppFontWeights.regular),
  attention(AppFontWeights.bold),
  danger(AppFontWeights.bold);

  StatusTone(this.weight);

  final FontWeight weight;

  Color colorIn(AppColors colors) {
    return switch (this) {
      StatusTone.normal => colors.ink,
      StatusTone.muted => colors.inkMuted,
      StatusTone.attention => colors.attention,
      StatusTone.danger => colors.danger,
    };
  }
}

class StatusLabel extends StatelessWidget {
  const StatusLabel({
    required this.text,
    required this.tone,
    super.key,
    this.icon,
  });

  final String text;
  final StatusTone tone;
  final AppIconKind? icon;

  @override
  Widget build(BuildContext context) {
    final AppIconKind? iconKind = icon;
    final Color color = tone.colorIn(context.colors);
    final TextStyle style = context.textStyles.small.copyWith(
      color: color,
      fontWeight: tone.weight,
    );

    return Row(
      mainAxisSize: MainAxisSize.min,
      children: <Widget>[
        if (iconKind != null)
          AppIcon(iconKind, size: AppIconSize.small, color: color),
        if (iconKind != null) const SizedBox(width: AppSpacing.space1),
        Flexible(child: Text(text, style: style)),
      ],
    );
  }
}
