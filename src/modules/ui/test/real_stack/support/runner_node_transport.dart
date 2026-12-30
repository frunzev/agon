import 'dart:async';
import 'dart:convert';

import 'package:agent_orchestration/shared/bridge/codecs/json_values.dart';
import 'package:agent_orchestration/shared/bridge/native/node_entry_point.dart';
import 'package:agent_orchestration/shared/bridge/node/node_reply.dart';
import 'package:agent_orchestration/shared/bridge/node/node_transport.dart';

import 'runner_node_process.dart';

final class RunnerNodeTransport implements NodeTransport {
  RunnerNodeTransport(this._node);

  final RunnerNodeProcess _node;
  Future<void> _earlierExchange = Future<void>.value();

  @override
  Future<String> exchange({
    required NodeEntryPoint entryPoint,
    required String inputJson,
  }) {
    final Future<String> reply = _exchangeAfter(_earlierExchange, inputJson);
    _earlierExchange = reply.then((String _) {});
    return reply;
  }

  @override
  Future<String> stop() async {
    await _node.stop();
    return jsonEncode(<String, Object?>{successReplyField: null});
  }

  Future<String> _exchangeAfter(Future<void> earlier, String inputJson) async {
    await earlier;
    try {
      final Object? answer = await _node.run(
        decodeObject(jsonDecode(inputJson)),
      );
      return jsonEncode(<String, Object?>{successReplyField: answer});
    } on RunnerNodeFailure catch (failure) {
      return jsonEncode(<String, Object?>{errorReplyField: failure.message});
    }
  }
}
