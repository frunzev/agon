import 'package:agent_orchestration/shared/data/node_backed/identifier_order.dart';

List<T> listInIdentifierOrder<T>(
  List<T> listing, {
  required String Function(T listed) identify,
}) {
  List<T> ordered = List<T>.unmodifiable(<T>[]);
  for (final T record in listing) {
    ordered = placeInIdentifierOrder(
      ordered,
      record: record,
      identify: identify,
    );
  }
  return ordered;
}
