import 'package:agent_orchestration/data/models/wire_named.dart';

enum AgonPlacement implements WireNamed {
  popup('popup', 'Popup'),
  panel('panel', 'Panel'),
  both('both', 'Both');

  AgonPlacement(this.wireName, this.label);

  @override
  final String wireName;
  final String label;

  bool get showsPopup => this != panel;

  bool get showsPanel => this != popup;

  static AgonPlacement decode(Object? json) => decodeWireName(values, json);
}
