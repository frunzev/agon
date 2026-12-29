import 'dart:async';

import 'package:flutter/widgets.dart';

const Duration refreshInterval = Duration(seconds: 5);

class PeriodicRefresh extends StatefulWidget {
  const PeriodicRefresh({
    required this.onRefresh,
    required this.child,
    super.key,
  });

  final VoidCallback onRefresh;
  final Widget child;

  @override
  State<PeriodicRefresh> createState() => _PeriodicRefreshState();
}

class _PeriodicRefreshState extends State<PeriodicRefresh> {
  late final Timer _refreshes;

  @override
  void initState() {
    super.initState();
    _refreshes = Timer.periodic(refreshInterval, (_) => widget.onRefresh());
  }

  @override
  void dispose() {
    _refreshes.cancel();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) => widget.child;
}
