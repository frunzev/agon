const String noAccountFailureKind = 'no_account';
const String pairAgainFailureKind = 'pair_again';
const String otherDeviceFailureKind = 'other_device';
const String serverUnreachableFailureKind = 'server_unreachable';

final class NodeCommandFailure implements Exception {
  const NodeCommandFailure(this.message, {this.kind});

  final String message;
  final String? kind;

  @override
  String toString() => 'NodeCommandFailure: $message';
}
