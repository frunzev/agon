import 'package:agent_orchestration/shared/theme/app_colors.dart';
import 'package:flutter/widgets.dart';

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
