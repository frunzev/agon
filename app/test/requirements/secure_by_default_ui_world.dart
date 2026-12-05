import 'package:flutter_test/flutter_test.dart';

import 'linked_pairing.dart';

final class SecureByDefaultUiWorld {
  SecureByDefaultUiWorld({required this.tester});

  final WidgetTester tester;
  final List<String> askedFields = <String>[];
  final List<String> settingControlTexts = <String>[];
  int hiddenInputCount = 0;
  String? _clientName;
  LinkedPairing? _linkedPairing;

  String get clientName {
    final String? name = _clientName;
    if (name == null) {
      throw StateError('no client is paired');
    }
    return name;
  }

  set clientName(String name) => _clientName = name;

  LinkedPairing get linkedPairing {
    final LinkedPairing? linked = _linkedPairing;
    if (linked == null) {
      throw StateError('nothing was paired');
    }
    return linked;
  }

  set linkedPairing(LinkedPairing linked) => _linkedPairing = linked;
}
