import 'dart:math';

import 'package:agent_orchestration/shared/bridge/codecs/change_values.dart'
    as node;
import 'package:agent_orchestration/shared/bridge/node/node_command_channel.dart';
import 'package:agent_orchestration/shared/data/node_backed.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';
import '../../bridge/node/support/feed_poll_transport.dart';
import 'support/synchronization_rig.dart';

const int _iterations = 20;
const int _mostLists = 6;

final class _LoadedList implements NodeSynchronized {
  _LoadedList({required this.isReadable});

  final bool isReadable;
  int loads = 0;

  @override
  Future<void> load() async {
    loads += 1;
    if (!isReadable) {
      throw const FormatException('this list cannot be read');
    }
  }

  @override
  Future<void> applyChange(node.ChangeTopic topic) => load();
}

void main() {
  test(
    'test_start_property_an_unreadable_list_leaves_the_others_loaded',
    () async {
      final Random random = seededRandom(96311);
      for (int i = 0; i < _iterations; i += 1) {
        final int listCount = 1 + random.nextInt(_mostLists);
        final List<_LoadedList> lists = <_LoadedList>[
          for (int list = 0; list < listCount; list += 1)
            _LoadedList(isReadable: random.nextBool()),
        ];
        final NodeSynchronization synchronization = NodeSynchronization(
          channel: NodeCommandChannel(
            transport: FeedPollTransport(
              answer: SynchronizationNode(startSequence: 1).answer,
            ),
          ),
          repositoriesInLoadOrder: lists,
          retryDelay: Duration.zero,
          recheckAppServer: AppServerRecheckCounter().recheck,
        );

        await synchronization.start();
        await synchronization.stop();

        expect(<int>[
          for (final _LoadedList list in lists) list.loads,
        ], everyElement(1));
      }
    },
  );
}
