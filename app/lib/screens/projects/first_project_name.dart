const String firstProjectName = 'my-project';
const String _copyNumberSeparator = '-';
const int _firstCopyNumber = 2;

typedef ProjectNameCheck = bool Function(String projectName);

String chooseFreeProjectName(ProjectNameCheck isNameTaken) {
  String candidate = firstProjectName;
  int nextCopyNumber = _firstCopyNumber;

  while (isNameTaken(candidate)) {
    candidate = '$firstProjectName$_copyNumberSeparator$nextCopyNumber';
    nextCopyNumber += 1;
  }

  return candidate;
}
