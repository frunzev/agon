import 'package:agent_orchestration/shared/theme/app_colors.dart';
import 'package:agent_orchestration/shared/theme/app_spacing.dart';
import 'package:flutter/widgets.dart';

const Offset _shadowOffset = Offset(0, AppSpacing.space3);
const double _shadowBlur = AppSpacing.space6;

BoxDecoration buildFloatingPanelDecoration(AppColors colors) {
  return BoxDecoration(
    color: colors.raised,
    border: Border.all(color: colors.lineStrong),
    borderRadius: BorderRadius.circular(AppRadii.panel),
    boxShadow: <BoxShadow>[
      BoxShadow(
        color: colors.shadow,
        offset: _shadowOffset,
        blurRadius: _shadowBlur,
      ),
    ],
  );
}
