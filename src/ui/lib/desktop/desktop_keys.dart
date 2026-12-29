const String enterKey = 'enter';
const String spaceKey = 'space';
const String commandKey = 'command';
const String controlKey = 'control';
const String shiftKey = 'shift';
const Set<String> modifierKeys = <String>{
  commandKey,
  controlKey,
  shiftKey,
  'option',
};
const Set<String> movingKeys = <String>{
  'tab',
  'escape',
  'up',
  'down',
  'left',
  'right',
  'home',
  'end',
  'page_up',
  'page_down',
};
const Set<String> erasingKeys = <String>{'backspace', 'delete'};
final RegExp _characterKey = RegExp(r'^[a-z0-9]$');

bool isKnownKey(String key) {
  return key == enterKey ||
      key == spaceKey ||
      modifierKeys.contains(key) ||
      movingKeys.contains(key) ||
      erasingKeys.contains(key) ||
      _characterKey.hasMatch(key);
}
