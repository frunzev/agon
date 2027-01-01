import 'dart:async';

import 'package:flutter/widgets.dart';

const Duration pauseBetweenDecisions = Duration(milliseconds: 600);

class DecisionPause extends StatefulWidget {
  const DecisionPause({required this.child, super.key});

  final Widget child;

  static bool mayDecide(BuildContext context) {
    final _DecisionPauseState? pause = context
        .findAncestorStateOfType<_DecisionPauseState>();
    return pause == null || pause._startPause();
  }

  @override
  State<DecisionPause> createState() => _DecisionPauseState();
}

class _DecisionPauseState extends State<DecisionPause> {
  Timer? _pause;

  @override
  void dispose() {
    _pause?.cancel();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) => widget.child;

  bool _startPause() {
    if (_pause?.isActive ?? false) {
      return false;
    }
    _pause = Timer(pauseBetweenDecisions, () {});
    return true;
  }
}
