import 'dart:async';

import 'package:flutter/widgets.dart';

import 'package:agent_orchestration/presentation/problem_text.dart';

const Duration deviceListRefreshInterval = Duration(seconds: 20);

// The app server announces no change when it hears from a device again, so an
// open page has to ask when each device was last seen.
class DevicePresenceWatch extends StatefulWidget {
  const DevicePresenceWatch({
    required this.refreshDevices,
    required this.child,
    super.key,
  });

  final Future<void> Function() refreshDevices;
  final Widget child;

  @override
  State<DevicePresenceWatch> createState() => _DevicePresenceWatchState();
}

class _DevicePresenceWatchState extends State<DevicePresenceWatch> {
  Timer? _nextRefresh;

  @override
  void initState() {
    super.initState();
    unawaited(_refresh());
  }

  @override
  void dispose() {
    _nextRefresh?.cancel();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) => widget.child;

  Future<void> _refresh() async {
    try {
      await widget.refreshDevices();
    } on Object catch (problem) {
      if (describeProblemForPeople(problem) == null) {
        rethrow;
      }
    }
    if (mounted) {
      _nextRefresh = Timer(deviceListRefreshInterval, _refresh);
    }
  }
}
