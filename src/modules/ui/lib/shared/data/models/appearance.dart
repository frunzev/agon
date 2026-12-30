import 'package:agent_orchestration/shared/data/models/wire_named.dart';

enum Appearance implements WireNamed {
  dark('dark', 'Dark'),
  light('light', 'Light'),
  sameAsDevice('same_as_device', 'Same as the device');

  Appearance(this.wireName, this.label);

  @override
  final String wireName;
  final String label;

  static Appearance decode(Object? json) => decodeWireName(values, json);
}
