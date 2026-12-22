import 'package:agent_orchestration/bridge/codecs/json_values.dart';

Set<String> collectWireNames(List<WireNamed> choices) {
  final Set<String> wireNames = <String>{};
  for (final WireNamed choice in choices) {
    wireNames.add(choice.wireName);
  }
  return wireNames;
}
