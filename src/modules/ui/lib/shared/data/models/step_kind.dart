import 'package:agent_orchestration/shared/data/models/wire_named.dart';

enum StepKind implements WireNamed {
  agent('agent'),
  person('person');

  StepKind(this.wireName);

  @override
  final String wireName;

  static StepKind decode(Object? json) => decodeWireName(values, json);
}
