final class AgonAction {
  AgonAction({required this.name, required Map<String, Object?> arguments})
    : arguments = Map<String, Object?>.unmodifiable(arguments);

  final String name;
  final Map<String, Object?> arguments;
}
