import 'package:agent_orchestration/shared/data/models/wire_named.dart';

enum DiffLineChange implements WireNamed {
  unchanged('unchanged'),
  added('added'),
  removed('removed');

  DiffLineChange(this.wireName);

  @override
  final String wireName;

  static DiffLineChange decode(Object? json) => decodeWireName(values, json);
}

final class DiffLine {
  const DiffLine({required this.change, required this.text});

  final DiffLineChange change;
  final String text;
}
