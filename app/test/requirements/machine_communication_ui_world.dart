import 'package:flutter_test/flutter_test.dart';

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
