String buildLinePatch({
  required int number,
  required String oldText,
  required String newText,
}) {
  return '@@ -$number,1 +$number,1 @@\n-$oldText\n+$newText\n';
}
