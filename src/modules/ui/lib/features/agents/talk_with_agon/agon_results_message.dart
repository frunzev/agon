import 'package:agent_orchestration/features/agents/talk_with_agon/agon_note.dart';
import 'package:agent_orchestration/shared/data/models/attached_file.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/rules/attached_files.dart';
import 'package:agent_orchestration/shared/desktop/desktop_control.dart';

String writeAgonResults({
  required List<AgonResult> results,
  required DateTime askedAt,
  required DesktopControl? desktopControl,
  required DeviceId writtenOn,
}) {
  final bool mayShowScreen =
      desktopControl != null &&
      desktopControl.isAllowed &&
      !desktopControl.isPrivate;
  final List<AttachedFile> pictures = <AttachedFile>[];
  for (final AgonResult agonResult in results) {
    final AttachedFile? picture = agonResult.picture;
    if (picture != null && mayShowScreen) {
      pictures.add(picture);
    }
  }
  return writeAttachedFiles(
    text: writeAgonNote(
      AgonResultsNote(results, askedAt: askedAt),
      writtenOn: writtenOn,
    ),
    files: pictures,
  );
}
