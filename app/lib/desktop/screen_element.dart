final class ScreenElement {
  const ScreenElement({
    required this.application,
    required this.label,
    required this.isPartOfThisApp,
    required this.holdsSecret,
  });

  final String application;
  final String label;
  final bool isPartOfThisApp;
  final bool holdsSecret;
}
