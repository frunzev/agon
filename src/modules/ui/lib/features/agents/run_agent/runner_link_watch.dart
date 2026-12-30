import 'dart:async';

import 'package:agent_orchestration/shared/data/models/runner.dart';
import 'package:agent_orchestration/shared/presentation/problem_text.dart';
import 'package:flutter/widgets.dart';

typedef RunnerLinkCheck = Future<RunnerLink?> Function();
typedef RunnerLinkPageBuilder = Widget Function(
  BuildContext context,
  RunnerLink? link,
);

const Duration runnerLinkCheckInterval = Duration(seconds: 10);

class RunnerLinkWatch extends StatefulWidget {
  const RunnerLinkWatch({
    required this.checkLink,
    required this.builder,
    super.key,
  });

  final RunnerLinkCheck checkLink;
  final RunnerLinkPageBuilder builder;

  @override
  State<RunnerLinkWatch> createState() => _RunnerLinkWatchState();
}

class _RunnerLinkWatchState extends State<RunnerLinkWatch> {
  RunnerLink? _link;
  Timer? _nextCheck;

  @override
  void initState() {
    super.initState();
    unawaited(_checkLink());
  }

  @override
  void dispose() {
    _nextCheck?.cancel();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) => widget.builder(context, _link);

  Future<void> _checkLink() async {
    final RunnerLink? link = await _readLink();
    if (!mounted) {
      return;
    }

    setState(() => _link = link);
    _nextCheck = Timer(runnerLinkCheckInterval, _checkLink);
  }

  Future<RunnerLink?> _readLink() async {
    try {
      return await widget.checkLink();
    } on Object catch (problem) {
      if (describeProblemForPeople(problem) == null) {
        rethrow;
      }
      return null;
    }
  }
}
