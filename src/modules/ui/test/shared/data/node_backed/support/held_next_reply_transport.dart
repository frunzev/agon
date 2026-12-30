import 'dart:async';

import 'package:agent_orchestration/shared/bridge/native/node_entry_point.dart';
import 'package:agent_orchestration/shared/bridge/node/node_transport.dart';

import '../../../bridge/support/scripted_node_transport.dart';
import 'node_command_names.dart';

final class HeldNextReplyTransport implements NodeTransport {
  HeldNextReplyTransport({required this.answer});

  final NodeAnswer answer;
  String? _heldCommandName;
  Completer<void> _release = Completer<void>();
  Completer<void> _heldReplyArrival = Completer<void>();

  Future<void> get heldReplyArrival => _heldReplyArrival.future;

  void holdNextReply(String commandName) {
    _heldCommandName = commandName;
    _release = Completer<void>();
    _heldReplyArrival = Completer<void>();
  }

  void releaseHeldReply() => _release.complete();

  @override
  Future<String> exchange({
    required NodeEntryPoint entryPoint,
    required String inputJson,
  }) async {
    final String reply = answer(inputJson);
    final Object? commandName = readNodeCommandName(inputJson);
    if (commandName != _heldCommandName) {
      await Future<void>.delayed(Duration.zero);
      return reply;
    }

    _heldCommandName = null;
    _heldReplyArrival.complete();
    await _release.future;
    return reply;
  }

  @override
  Future<String> stop() {
    throw UnsupportedError('a held next reply transport is never stopped');
  }
}
