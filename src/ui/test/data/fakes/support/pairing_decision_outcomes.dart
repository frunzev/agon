const String acceptedPairingDecision = 'accepted';

Future<String> describePairingDecision(Future<Object?> deciding) {
  final Future<String> accepted = deciding.then(_reportAccepted);
  return accepted.catchError(_describeRefusal, test: _isStateError);
}

String _reportAccepted(Object? outcome) => acceptedPairingDecision;

bool _isStateError(Object error) => error is StateError;

String _describeRefusal(Object error) {
  if (error is StateError) {
    return error.message;
  }
  return '$error';
}
