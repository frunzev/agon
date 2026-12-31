import 'package:agent_orchestration/shared/data/repository/people_facing_refusal.dart';

const String noComputerProblem = 'Agon cannot control this device';
const String sandboxOnProblem =
    'The sandbox is on, so agents see and use nothing of this computer. '
    'Only the user can turn it off, on the page of this computer in Devices';
const String controlOffProblem =
    'The user has not allowed Agon to control this computer. Only the user '
    'can allow it, in Settings';
const String privateProblem =
    'The screen was private, so nothing was done. Look at the screen again '
    'and go on';
const String unreadableFocusProblem =
    'The app cannot read which field is in use, so it treats the screen as '
    'private';
const String noFocusProblem =
    'No field is in use, so there is nothing to type into. Click a field '
    'first';
const String unreadablePlaceProblem =
    'The app cannot read what is at this place, so nothing was done';
const String ownWindowProblem =
    'A window of Agon is there, and Agon may not touch its own windows';
const String otherApplicationProblem =
    'Another app came to the front while typing, so the typing stopped';
const String applicationNotBackProblem =
    'The app of this step did not come back to the front, so nothing was '
    'done. Look at the screen again';
const String deniedProblem =
    'The user denied this step. Do not try it another way';
const String withdrawnProblem = 'The question was closed without an answer';

final class DesktopRefusal extends PeopleFacingRefusal {
  DesktopRefusal(super.message);
}
