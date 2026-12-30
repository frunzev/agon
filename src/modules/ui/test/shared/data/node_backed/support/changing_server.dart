import 'dart:math';

import 'package:agent_orchestration/shared/bridge/codecs/change_values.dart'
    as node;
import 'package:agent_orchestration/shared/data/node_backed.dart';

import '../../../bridge/node/support/feed_poll_transport.dart';
import '../../../bridge/support/scripted_node_transport.dart';

const int mostKeptChanges = 4;
const int _firstSequence = 100;
const int _mostTravelTurns = 3;

final class ChangingServer {
  final Map<node.ChangeArea, int> _versions = <node.ChangeArea, int>{
    for (final node.ChangeArea area in node.ChangeArea.values) area: 0,
  };
  final Map<int, Object?> _keptNotifications = <int, Object?>{};
  int _latestSequence = _firstSequence;
  bool isAway = false;
  bool isRefusingLoads = false;

  void change(node.ChangeArea area) {
    _versions[area] = _versions[area]! + 1;
    _latestSequence += 1;
    _keptNotifications[_latestSequence] = <String, Object?>{
      'sequence': _latestSequence,
      'topic': node.AreaChanged(area: area).toJson(),
    };
    _keptNotifications.remove(_latestSequence - mostKeptChanges);
  }

  void handOverToBackupThatMissedOneChange() {
    _keptNotifications.remove(_latestSequence);
    _latestSequence -= 1;
    _versions.updateAll((node.ChangeArea _, int version) => version + 1);
  }

  int readVersion(node.ChangeArea area) {
    if (isAway || isRefusingLoads) {
      throw StateError('the app server does not answer');
    }
    return _versions[area]!;
  }

  Future<String> answerPoll(String inputJson) async {
    if (isAway) {
      return encodeErrorReply('the app server is away');
    }
    final int afterSequence = readPolledAfterSequence(inputJson);
    return encodeEventsReply(<Object?>[
      for (final MapEntry<int, Object?> kept in _keptNotifications.entries)
        if (kept.key > afterSequence) kept.value,
    ], latestSequence: _latestSequence);
  }
}

final class CopiedArea implements NodeSynchronized {
  CopiedArea({required this.server, required this.area, required this.random});

  final ChangingServer server;
  final node.ChangeArea area;
  final Random random;
  final FetchSequence _fetches = FetchSequence();
  int? version;
  int loads = 0;

  @override
  Future<void> load() async {
    loads += 1;
    final int fetch = _fetches.startFetch();
    await letFeedTurnsPass(random.nextInt(_mostTravelTurns));
    final int answeredVersion = server.readVersion(area);
    await letFeedTurnsPass(random.nextInt(_mostTravelTurns));

    if (_fetches.acceptIfNewest(fetch)) {
      version = answeredVersion;
    }
  }

  @override
  Future<void> applyChange(node.ChangeTopic topic) async {
    if (isChangeInAreas(topic, <node.ChangeArea>{area})) {
      await load();
    }
  }
}
