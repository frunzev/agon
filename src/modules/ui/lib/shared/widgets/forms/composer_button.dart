import 'package:agent_orchestration/shared/icons/app_icon.dart';
import 'package:agent_orchestration/shared/icons/app_icon_kind.dart';
import 'package:agent_orchestration/shared/theme/app_colors.dart';
import 'package:agent_orchestration/shared/theme/app_spacing.dart';
import 'package:agent_orchestration/shared/theme/layout_density.dart';
import 'package:agent_orchestration/shared/theme/theme_context.dart';
import 'package:flutter/material.dart';

const String sendMessageLabel = 'Send';
const String stopAgentLabel = 'Stop';
const double _stopMarkExtent = 10;
const double _stopMarkRadius = 2;

enum ComposerButtonKind {
  send(sendMessageLabel),
  sendWithoutText(sendMessageLabel),
  stop(stopAgentLabel);

  ComposerButtonKind(this.label);

  final String label;

  Color fillIn(AppColors colors) {
    return switch (this) {
      ComposerButtonKind.sendWithoutText => colors.line,
      ComposerButtonKind.send || ComposerButtonKind.stop => colors.actionFill,
    };
  }

  Color markIn(AppColors colors) {
    return switch (this) {
      ComposerButtonKind.sendWithoutText => colors.inkMuted,
      ComposerButtonKind.send || ComposerButtonKind.stop => colors.onFill,
    };
  }
}

class ComposerButton extends StatelessWidget {
  const ComposerButton({
    required this.kind,
    required this.onPressed,
    super.key,
  });

  final ComposerButtonKind kind;
  final VoidCallback? onPressed;

  @override
  Widget build(BuildContext context) {
    final AppColors colors = context.colors;
    final double extent = AppSizes.controlHeightFor(LayoutDensity.of(context));

    return Tooltip(
      message: kind.label,
      excludeFromSemantics: true,
      child: Semantics(
        label: kind.label,
        child: TextButton(
          onPressed: onPressed,
          style: ButtonStyle(
            fixedSize: WidgetStatePropertyAll<Size>(Size.square(extent)),
            minimumSize: WidgetStatePropertyAll<Size>(Size.square(extent)),
            padding: const WidgetStatePropertyAll<EdgeInsets>(EdgeInsets.zero),
            shape: const WidgetStatePropertyAll<OutlinedBorder>(
              CircleBorder(),
            ),
            backgroundColor: WidgetStatePropertyAll<Color>(
              kind.fillIn(colors),
            ),
            overlayColor: const WidgetStatePropertyAll<Color>(
              AppColors.transparent,
            ),
            side: WidgetStateProperty<BorderSide?>.fromMap(
              <WidgetStatesConstraint, BorderSide?>{
                WidgetState.focused: BorderSide(
                  color: colors.ink,
                  width: AppBorders.selected,
                ),
              },
            ),
            tapTargetSize: MaterialTapTargetSize.shrinkWrap,
            mouseCursor: WidgetStateMouseCursor.clickable,
          ),
          child: _buildMark(colors),
        ),
      ),
    );
  }

  Widget _buildMark(AppColors colors) {
    final Color markColor = kind.markIn(colors);
    if (kind == ComposerButtonKind.stop) {
      return Container(
        width: _stopMarkExtent,
        height: _stopMarkExtent,
        decoration: BoxDecoration(
          color: markColor,
          borderRadius: BorderRadius.circular(_stopMarkRadius),
        ),
      );
    }
    return AppIcon(AppIconKind.send, color: markColor);
  }
}
