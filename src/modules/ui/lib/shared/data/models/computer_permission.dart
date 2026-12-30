import 'package:agent_orchestration/shared/data/models/wire_named.dart';

enum ComputerPermission implements WireNamed {
  openPages('open_pages'),
  openTerminals('open_terminals');

  ComputerPermission(this.wireName);

  @override
  final String wireName;

  static ComputerPermission decode(Object? json) {
    return decodeWireName(values, json);
  }
}
