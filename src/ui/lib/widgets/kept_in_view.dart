import 'package:flutter/rendering.dart';
import 'package:flutter/widgets.dart';

const double _newestPartHeight = 100;

class KeptInView extends SingleChildRenderObjectWidget {
  const KeptInView({required Widget super.child, super.key});

  @override
  RenderKeptInView createRenderObject(BuildContext context) {
    return RenderKeptInView();
  }
}

class RenderKeptInView extends RenderProxyBox {
  double? _heightInView;

  @override
  void performLayout() {
    super.performLayout();
    if (size.height != _heightInView) {
      _heightInView = size.height;
      WidgetsBinding.instance.addPostFrameCallback(_showNewestPart);
    }
  }

  void _showNewestPart(Duration _) {
    showOnScreen(
      rect: Rect.fromLTRB(
        0,
        size.height - _newestPartHeight,
        size.width,
        size.height,
      ),
    );
  }
}
