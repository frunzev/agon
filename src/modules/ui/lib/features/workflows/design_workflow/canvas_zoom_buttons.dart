import 'package:agent_orchestration/shared/theme/app_spacing.dart';
import 'package:agent_orchestration/shared/widgets/app_button.dart';
import 'package:flutter/material.dart';

const String zoomOutLabel = '−';
const String zoomInLabel = '+';
const String fitLabel = 'Fit';
const String _zoomOutHint = 'Zoom out';
const String _zoomInHint = 'Zoom in';

class CanvasZoomButtons extends StatelessWidget {
  const CanvasZoomButtons({
    required this.onZoomOut,
    required this.onZoomIn,
    required this.onFit,
    super.key,
  });

  final VoidCallback onZoomOut;
  final VoidCallback onZoomIn;
  final VoidCallback onFit;

  @override
  Widget build(BuildContext context) {
    return Row(
      mainAxisSize: MainAxisSize.min,
      spacing: AppSpacing.space1,
      children: <Widget>[
        _HintedSymbolButton(
          symbol: zoomOutLabel,
          hint: _zoomOutHint,
          onPressed: onZoomOut,
        ),
        _HintedSymbolButton(
          symbol: zoomInLabel,
          hint: _zoomInHint,
          onPressed: onZoomIn,
        ),
        AppButton.secondary(label: fitLabel, onPressed: onFit),
      ],
    );
  }
}

class _HintedSymbolButton extends StatelessWidget {
  const _HintedSymbolButton({
    required this.symbol,
    required this.hint,
    required this.onPressed,
  });

  final String symbol;
  final String hint;
  final VoidCallback onPressed;

  @override
  Widget build(BuildContext context) {
    return Tooltip(
      message: hint,
      excludeFromSemantics: true,
      child: Semantics(
        label: hint,
        child: AppButton.secondary(label: symbol, onPressed: onPressed),
      ),
    );
  }
}
