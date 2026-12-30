import 'package:agent_orchestration/shared/data/models/run.dart';

final class AgonProgress {
  AgonProgress({required this.askedAt, required List<String?> doneItemIds})
    : doneItemIds = List<String?>.unmodifiable(doneItemIds);

  final DateTime askedAt;
  final List<String?> doneItemIds;

  bool isAbout(ChatMessage question) => askedAt.isAtSameMomentAs(question.at);
}
