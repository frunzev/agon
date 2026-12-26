const String newSitesStart = 'Can now reach ';
const String _goneSitesStart = 'Can no longer reach ';
const String _reorderedSites = 'Same sites in another order';
const String _listSeparator = ', ';
const String _sentenceSeparator = '. ';
const Map<String, String> _timeUnits = <String, String>{
  'h': 'h',
  'm': 'min',
  's': 's',
};
final RegExp _listMarks = RegExp(r'[\[\]"]');

String describeTimeLimit(String documentValue) {
  final int unitStart = documentValue.length - 1;
  final String unit = documentValue.substring(unitStart);
  final String amount = documentValue.substring(0, unitStart);
  return '$amount ${_timeUnits[unit]}';
}

String describeSiteChange({required String? before, required String? after}) {
  final Set<String> sitesBefore = _readSites(before);
  final Set<String> sitesAfter = _readSites(after);
  final Set<String> newSites = sitesAfter.difference(sitesBefore);
  final Set<String> goneSites = sitesBefore.difference(sitesAfter);

  final List<String> sentences = <String>[
    if (newSites.isNotEmpty) '$newSitesStart${newSites.join(_listSeparator)}',
    if (goneSites.isNotEmpty)
      '$_goneSitesStart${goneSites.join(_listSeparator)}',
  ];
  if (sentences.isEmpty) {
    return _reorderedSites;
  }
  return sentences.join(_sentenceSeparator);
}

List<String> readNewSites(String siteChange) {
  if (!siteChange.startsWith(newSitesStart)) {
    return const <String>[];
  }
  final String newSites = siteChange.split(_sentenceSeparator).first;
  return newSites.substring(newSitesStart.length).split(_listSeparator);
}

Set<String> _readSites(String? documentValue) {
  if (documentValue == null) {
    return const <String>{};
  }
  final String sites = documentValue.replaceAll(_listMarks, '');
  return sites.split(_listSeparator).toSet();
}
