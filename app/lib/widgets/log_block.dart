import 'package:flutter/widgets.dart';

import 'package:agent_orchestration/theme/app_colors.dart';

enum LineTone {
  normal(AppColors.ink),
  danger(AppColors.danger);

  LineTone(this.color);

  final Color color;
}

enum CursorVisibility { hidden, shown }
