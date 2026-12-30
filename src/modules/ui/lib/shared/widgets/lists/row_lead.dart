import 'package:agent_orchestration/shared/icons/app_icon.dart';
import 'package:agent_orchestration/shared/icons/app_icon_kind.dart';
import 'package:agent_orchestration/shared/theme/app_colors.dart';
import 'package:agent_orchestration/shared/theme/app_spacing.dart';
import 'package:agent_orchestration/shared/theme/theme_context.dart';
import 'package:flutter/widgets.dart';

enum RowLeadTone {
  muted,
  attention,
  danger,
  active;

  Color colorIn(AppColors colors) {
    return switch (this) {
      RowLeadTone.muted => colors.inkMuted,
      RowLeadTone.attention => colors.attention,
      RowLeadTone.danger => colors.danger,
      RowLeadTone.active => colors.action,
    };
  }
}

class RowLead extends StatelessWidget {
  const RowLead({required this.icon, required this.tone, super.key});

  static const double width = AppSpacing.space5;

  final AppIconKind icon;
  final RowLeadTone tone;

  @override
  Widget build(BuildContext context) {
    return SizedBox(
      width: width,
      child: Center(child: AppIcon(icon, color: tone.colorIn(context.colors))),
    );
  }
}
