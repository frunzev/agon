import 'package:agent_orchestration/shared/bridge/codecs/change_values.dart'
    as node;
import 'package:agent_orchestration/shared/bridge/codecs/unconfirmed_values.dart'
    as node;
import 'package:agent_orchestration/shared/bridge/commands/confirm_commands.dart';
import 'package:agent_orchestration/shared/bridge/node/node_command_channel.dart';
import 'package:agent_orchestration/shared/data/models/unconfirmed_item.dart';
import 'package:agent_orchestration/shared/data/node_backed.dart';
import 'package:agent_orchestration/shared/data/repository/unconfirmed_work_repository.dart';
import 'package:flutter/foundation.dart';

final class NodeBackedUnconfirmedWorkRepository extends ChangeNotifier
    implements UnconfirmedWorkRepository, NodeSynchronized {
  NodeBackedUnconfirmedWorkRepository({required NodeCommandChannel channel})
    : _channel = channel;

  final NodeCommandChannel _channel;
  final FetchSequence _fetches = FetchSequence();
  List<UnconfirmedItem> _items = const <UnconfirmedItem>[];

  @override
  List<UnconfirmedItem> listUnconfirmed() => _items;

  @override
  Future<void> load() async {
    final int fetch = _fetches.startFetch();
    final List<node.UnconfirmedItem> items = await executeNodeCommand(
      _channel,
      const ListUnconfirmedCommand(),
    );
    if (!_fetches.acceptIfNewest(fetch)) {
      return;
    }

    _items = List<UnconfirmedItem>.unmodifiable(<UnconfirmedItem>[
      for (final node.UnconfirmedItem item in items) _mapItem(item),
    ]);
    notifyListeners();
  }

  @override
  Future<void> applyChange(node.ChangeTopic topic) async {
    switch (topic) {
      case node.AreaChanged(area: node.ChangeArea.devices):
      case node.AreaChanged(area: node.ChangeArea.workspaces):
      case node.AreaChanged(area: node.ChangeArea.projects):
      case node.AreaChanged(area: node.ChangeArea.skills):
      case node.AreaChanged(area: node.ChangeArea.rules):
      case node.AreaChanged(area: node.ChangeArea.tasks):
        await load();
      case node.AreaChanged():
      case node.RunChanged():
        return;
    }
  }

  @override
  Future<void> confirmItem(UnconfirmedItem shown) async {
    try {
      await executeNodeCommand(
        _channel,
        ConfirmItemCommand(
          kind: node.UnconfirmedKind.values.byName(shown.kind.name),
          itemId: shown.itemId,
          fingerprint: shown.fingerprint,
        ),
      );
    } on Object {
      await runLoggingNodeFailures(load);
      rethrow;
    }
    await load();
  }
}

UnconfirmedItem _mapItem(node.UnconfirmedItem item) {
  return UnconfirmedItem(
    kind: UnconfirmedKind.values.byName(item.kind.name),
    itemId: item.itemId,
    name: item.name,
    isFinished: item.isFinished,
    facts: <UnconfirmedFact>[
      for (final node.UnconfirmedFact fact in item.facts)
        UnconfirmedFact(label: fact.label, text: fact.text),
    ],
    fingerprint: item.fingerprint,
  );
}
