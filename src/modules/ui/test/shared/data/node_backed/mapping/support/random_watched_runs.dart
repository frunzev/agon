import 'dart:math';

import 'package:agent_orchestration/shared/bridge/codecs/live_run_values.dart'
    as node;
import 'package:agent_orchestration/shared/data/models/run.dart';

import '../../../../bridge/support/random_live_json.dart';
import 'live_run_views.dart';

typedef WatchedRun = ({Run run, node.WatchView view});

WatchedRun randomWatchedRun(Random random) {
  final Run run = randomLiveRun(random);
  final node.WatchView view = node.WatchView.fromJson(
    randomWatchViewJson(random),
  );
  return (run: run, view: view);
}
