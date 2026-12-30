import 'dart:convert';

Object? readNodeCommandName(String inputJson) {
  final Map<String, Object?> command =
      jsonDecode(inputJson) as Map<String, Object?>;
  return command['command'];
}
