import 'package:agent_orchestration/data/models/wire_named.dart';

const String _formerPopupAndPanelName = 'both';

enum AgonPlacement implements WireNamed {
  bottom('bottom', 'Bottom', 'Message box under the page'),
  popup('popup', 'Popup', 'Chat over the page'),
  panel('panel', 'Right', 'Chat to the right of the page');

  AgonPlacement(this.wireName, this.label, this.detail);

  @override
  final String wireName;
  final String label;
  final String detail;

  static AgonPlacement decode(Object? json) {
    if (json == _formerPopupAndPanelName) {
      return AgonPlacement.popup;
    }
    return decodeWireName(values, json);
  }
}
