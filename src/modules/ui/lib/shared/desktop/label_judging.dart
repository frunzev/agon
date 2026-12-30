import 'package:agent_orchestration/shared/desktop/screen_element.dart';
import 'package:agent_orchestration/shared/desktop/sensitive_words.dart';
import 'package:agent_orchestration/shared/desktop/step_purpose.dart';

const Set<String> _settingApplications = <String>{
  'system settings',
  'system preferences',
  'settings',
  'gnome-control-center',
};
const List<String> _terminalNames = <String>[
  'term',
  'consol',
  'konsole',
  'shell',
  'zsh',
  'bash',
  'fish',
  'tmux',
  'alacritty',
  'ghostty',
  'kitty',
  'warp',
];
final RegExp _searchWord = RegExp(
  r'(?<![\p{L}\p{N}._/\\-])search(?![\p{L}\p{N}_/\\-]|\.\p{L})',
  unicode: true,
);
final RegExp _bareYes = RegExp(
  r'^[^\p{L}\p{N}]*(si|da)[^\p{L}\p{N}]*$',
  unicode: true,
);
final RegExp _paymentField = RegExp(
  r'\b(card number|credit card|debit card|cardholder|name on card|cvc|cvv|'
  r'security code|expiry|expiration|iban)\b',
);
final RegExp _whiteSpace = RegExp(r'\s+');
final RegExp _unjudgeableCharacter = RegExp(
  r'(?![\x00-\x7F])[\p{L}\p{M}\p{N}\p{Cf}\p{So}]',
  unicode: true,
);

String readOwnLabel(ScreenElement element) {
  return element.label.split('\n').first.trim();
}

bool isSecretField(ScreenElement element) {
  return element.holdsSecret ||
      _paymentField.hasMatch(_simplify(element.label));
}

bool isSearchField(ScreenElement element) {
  return !_isInTerminal(element) &&
      _searchWord.hasMatch(_simplify(readOwnLabel(element)));
}

bool _isInTerminal(ScreenElement element) {
  final String names = _simplify('${element.application} ${element.label}');
  return _terminalNames.any(names.contains);
}

StepPurpose judgeElement(ScreenElement element) {
  if (_settingApplications.contains(_simplify(element.application))) {
    return StepPurpose.changeSetting;
  }

  final String label = _simplify(element.label);
  final StepPurpose? named = findNamedPurpose(label);
  if (named != null) {
    return named;
  }
  final String ownLabel = _simplify(readOwnLabel(element));
  return _bareYes.hasMatch(ownLabel)
      ? StepPurpose.unclear
      : StepPurpose.ordinary;
}

StepPurpose judgePressedElement(ScreenElement element) {
  final StepPurpose judged = judgeElement(element);
  final String ownLabel = readOwnLabel(element);
  final bool isUnreadable =
      ownLabel.isEmpty || _unjudgeableCharacter.hasMatch(ownLabel);
  if (judged == StepPurpose.ordinary && isUnreadable) {
    return StepPurpose.unclear;
  }
  return judged;
}

String _simplify(String text) {
  return text.toLowerCase().replaceAll(_whiteSpace, ' ').trim();
}
