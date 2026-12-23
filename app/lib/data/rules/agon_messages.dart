const String _agonOpening = 'Agon: ';

String signAsAgon(String text) => '$_agonOpening$text';

String? readAgonMessage(String text) {
  if (!text.startsWith(_agonOpening)) {
    return null;
  }
  return text.substring(_agonOpening.length);
}
