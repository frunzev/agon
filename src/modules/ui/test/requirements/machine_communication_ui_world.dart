import 'package:agent_orchestration/shared/data/app_dependencies.dart';
import 'package:agent_orchestration/shared/data/node_backed.dart';
import 'package:agent_orchestration/shared/navigation/app_navigation.dart';
import 'package:flutter_test/flutter_test.dart';

import '../features/main_window/startup/support/pending_app_starts.dart';
import '../shared/data/node_backed/support/join_words_node.dart';
import '../shared/data/node_backed/support/network_reach_node.dart';
import '../support/fakes.dart';
import 'terminal_ui_world.dart';

const List<String> exampleTranscriptWords = <String>[
  'maple',
  'orbit',
  'amber',
  'fountain',
];

final class MachineCommunicationUiWorld {
  MachineCommunicationUiWorld({
    required this.tester,
    required this.transcriptWords,
  });

  final WidgetTester tester;
  final List<String> transcriptWords;
  final PendingAppStarts appStarts = PendingAppStarts();
  late final TerminalUiWorld terminals = TerminalUiWorld(tester: tester);
  Object? startProblem;
  NodeBackedPairingRepository? openJoin;
  late AppDependencies networkDependencies;
  late String runnerName;
  late String clientNetwork;
  late JoinWordsNode joinWordsNode;
  late NetworkReachNode networkReachNode;
  late FakeNetworkReachRepository reachBeforeStart;
  late AppNavigation joinNavigation;
  String? _clientName;
  String? _joiningMachineName;

  String get clientName => _requireName(_clientName, 'no client is paired');

  set clientName(String name) => _clientName = name;

  String get joiningMachineName =>
      _requireName(_joiningMachineName, 'no machine asks to join');

  set joiningMachineName(String name) => _joiningMachineName = name;

  String _requireName(String? name, String problem) {
    if (name == null) {
      throw StateError(problem);
    }
    return name;
  }
}
