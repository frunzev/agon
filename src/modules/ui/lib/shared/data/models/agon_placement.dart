import 'package:agent_orchestration/shared/data/models/wire_named.dart';

const Set<String> _formerPopupNames = <String>{'both', 'bottom'};

enum AgonPlacement implements WireNamed {
  popup('popup', 'Popup', 'Over the page'),
  panel('panel', 'Right', 'To the right of the page');

  AgonPlacement(this.wireName, this.label, this.detail);

  @override
  final String wireName;
  final String label;
  final String detail;

  static AgonPlacement decode(Object? json) {
    if (_formerPopupNames.contains(json)) {
      return AgonPlacement.popup;
    }
    return decodeWireName(values, json);
  }
}
