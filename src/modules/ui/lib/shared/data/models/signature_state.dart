import 'package:agent_orchestration/shared/data/models/wire_named.dart';

enum SignatureState implements WireNamed {
  signed('signed'),
  notSignedYet('not_signed_yet'),
  changedNotSigned('changed_not_signed');

  SignatureState(this.wireName);

  @override
  final String wireName;

  static SignatureState decode(Object? json) => decodeWireName(values, json);
}
