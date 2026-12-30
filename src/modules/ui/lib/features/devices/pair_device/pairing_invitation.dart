import 'package:agent_orchestration/shared/data/models/pairing.dart';
import 'package:agent_orchestration/shared/data/rules/setup_input_rules.dart';

const String _invitationScheme = 'agent-orchestration';
const String _invitationPath = 'pair';
const String _versionField = 'v';
const String _codeField = 'code';
const String _serverField = 'server';
const String _currentVersion = '1';

String encodePairingInvitation(PairingInvitation invitation) {
  final Uri link = Uri(
    scheme: _invitationScheme,
    path: _invitationPath,
    queryParameters: <String, String>{
      _versionField: _currentVersion,
      _codeField: invitation.code,
      _serverField: invitation.serverAddress,
    },
  );

  return link.toString();
}

bool isPairingLink(String text) {
  return text.trimLeft().startsWith('$_invitationScheme:');
}

Map<String, String>? _readInvitationFields(String text) {
  final Uri? link = Uri.tryParse(text.trim());
  if (link?.scheme != _invitationScheme || link?.path != _invitationPath) {
    return null;
  }
  try {
    return link?.queryParameters;
  } on FormatException {
    return null;
  }
}

PairingInvitation decodePairingInvitation(String text) {
  final Map<String, String>? fields = _readInvitationFields(text);
  if (fields == null) {
    throw FormatException('This is not a pairing code', text);
  }
  if (fields[_versionField] != _currentVersion) {
    throw FormatException('This pairing code needs a newer app', text);
  }

  final String? code = fields[_codeField];
  final String? serverAddress = fields[_serverField];
  if (code == null || serverAddress == null) {
    throw FormatException('This pairing code is incomplete', text);
  }
  if (describeServerAddressProblem(serverAddress) != null) {
    throw FormatException(
      'This pairing code has a broken server address',
      text,
    );
  }
  return PairingInvitation(code: code, serverAddress: serverAddress);
}
