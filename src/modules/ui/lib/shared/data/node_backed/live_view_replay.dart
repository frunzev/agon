import 'package:agent_orchestration/shared/bridge/codecs/live_run_values.dart'
    as node;
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/run.dart';
import 'package:agent_orchestration/shared/data/node_backed/mapping.dart';

typedef ArrivedLiveView = ({int arrival, node.WatchView view, DateTime at});

final class LiveViewReplay {
  final Map<RunId, List<ArrivedLiveView>> _arrivedViews =
      <RunId, List<ArrivedLiveView>>{};

  void remember(RunId runId, ArrivedLiveView arrived) {
    if (arrived.view.events.isEmpty) {
      return;
    }
    _arrivedViews.putIfAbsent(runId, () => <ArrivedLiveView>[]).add(arrived);
  }

  Run replayOnto(Run run, {required int read}) {
    final List<ArrivedLiveView> laterViews =
        _arrivedViews[run.id] ?? <ArrivedLiveView>[];
    laterViews.removeWhere(
      (ArrivedLiveView arrived) => arrived.arrival < read,
    );

    Run replayed = run;
    for (final ArrivedLiveView arrived in laterViews) {
      replayed = applyLiveRunView(
        run: replayed,
        view: arrived.view,
        at: arrived.at,
      );
    }
    return replayed;
  }
}
