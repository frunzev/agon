import 'package:flutter/widgets.dart';

import 'package:agent_orchestration/theme/app_colors.dart';

enum LineTone {
  normal,
  danger;

  Color colorIn(AppColors colors) {
    return switch (this) {
      LineTone.normal => colors.ink,
      LineTone.danger => colors.danger,
    };
  }
}

enum CursorVisibility { hidden, shown }
