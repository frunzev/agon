import 'package:agent_orchestration/data/gallery/gallery_moments.dart';
import 'package:agent_orchestration/data/models/run.dart';
import 'package:agent_orchestration/data/models/tool_activity.dart';

const String galleryPlanStepName = 'plan';
const String galleryBuildStepName = 'build-ios';
const String galleryReleaseLanePath = 'ios/fastlane/lanes/release.rb';
const String _bashToolName = 'Bash';
const String _editToolName = 'Edit';
const String _firstBuildCallId = 'toolu_01QbX7release';
const String _signingEditCallId = 'toolu_01Fa3signing';
const String _secondBuildCallId = 'toolu_01Hc9rebuild';
const String _archiveCommand =
    'xcodebuild -scheme App -configuration Release '
    '-archivePath build/App.xcarchive archive';
const String _fastlaneCommand = 'cd ios && bundle exec fastlane ios release';

const String _releaseLaneBefore =
    'lane :release do\n'
    '  build_app(\n'
    '    scheme: "App",\n'
    '    export_method: "app-store"\n'
    '  )\n'
    'end';

const String _releaseLaneAfter =
    'lane :release do\n'
    '  sync_code_signing(type: "appstore", readonly: true)\n'
    '  build_app(\n'
    '    scheme: "App",\n'
    '    export_method: "app-store",\n'
    '    codesigning_identity: "Apple Distribution"\n'
    '  )\n'
    'end';

const String _releaseLaneEditInput =
    '{\n'
    '  "file_path": "$galleryReleaseLanePath",\n'
    '  "old_string": "lane :release do\\n  build_app(",\n'
    '  "new_string": "lane :release do\\n  sync_code_signing(…)"\n'
    '}';

const String _releaseLanePatch =
    '@@ -12,6 +12,8 @@\n'
    ' lane :release do\n'
    '+  sync_code_signing(type: "appstore", readonly: true)\n'
    '   build_app(\n'
    '     scheme: "App",\n'
    '-    export_method: "app-store"\n'
    '+    export_method: "app-store",\n'
    '+    codesigning_identity: "Apple Distribution"\n'
    '   )\n'
    ' end\n';

const String _failedArchiveOutput =
    'note: Using codesigning identity override: Apple Distribution\n'
    'error: No signing certificate "Apple Distribution" found: No '
    '"Apple Distribution" signing certificate matching team ID "8XK2Q4" '
    'with a private key was found.\n'
    '** ARCHIVE FAILED **';

const String _passedArchiveOutput =
    '[14:07:31]: fastlane match: installed profile AppStore_com.acme.app\n'
    '[14:07:52]: ▸ Compiling 214 of 388 files\n'
    '[14:08:47]: ▸ Signing App.app with Apple Distribution: Acme Inc\n'
    '[14:08:50]: ** ARCHIVE SUCCEEDED **\n'
    '[14:08:50]: Build succeeded in 3 min 41 s';

LogLine _buildStepLine(DateTime at, String text) {
  return LogLine(
    at: at,
    stepName: galleryBuildStepName,
    text: text,
    isError: false,
    toolActivity: null,
  );
}

LogLine _buildStepErrorLine(DateTime at, String text) {
  return LogLine(
    at: at,
    stepName: galleryBuildStepName,
    text: text,
    isError: true,
    toolActivity: null,
  );
}

LogLine _buildToolLine({
  required DateTime at,
  required String text,
  required bool isError,
  required ToolActivity toolActivity,
}) {
  return LogLine(
    at: at,
    stepName: galleryBuildStepName,
    text: text,
    isError: isError,
    toolActivity: toolActivity,
  );
}

ToolCall _buildBashCall(String callId, String command) {
  return ToolCall(
    callId: callId,
    toolName: _bashToolName,
    input: command,
    fileChanges: const <FileChange>[],
  );
}

final List<LogLine> galleryRunningRunLog = List<LogLine>.unmodifiable(
  <LogLine>[
    _buildStepLine(galleryToday(14, 2, 11), 'Cloned acme/app into /workspace'),
    _buildStepLine(
      galleryToday(14, 2, 19),
      'Sandbox ready: new container, network allowlist on',
    ),
    _buildStepLine(
      galleryToday(14, 2, 20),
      'Agent started: claude, session 7c1e…a90f',
    ),
    LogLine(
      at: galleryToday(14, 3, 34),
      stepName: galleryPlanStepName,
      text:
          'Said: The release needs a signed iOS archive first, then the '
          'model training run on a GPU runner.',
      isError: false,
      toolActivity: null,
    ),
    _buildToolLine(
      at: galleryToday(14, 6),
      text: 'Ran xcodebuild -scheme App -configuration Release',
      isError: false,
      toolActivity: _buildBashCall(_firstBuildCallId, _archiveCommand),
    ),
    _buildToolLine(
      at: galleryToday(14, 6, 30),
      text: 'Build failed: no Apple Distribution certificate',
      isError: true,
      toolActivity: const ToolOutput(
        callId: _firstBuildCallId,
        text: _failedArchiveOutput,
      ),
    ),
    _buildStepLine(
      galleryToday(14, 6, 40),
      'Said: The release build uses automatic signing, but this runner has '
      'no Apple Distribution certificate. I can switch the release lane to '
      'the CI signing profile from the vault.',
    ),
    _buildToolLine(
      at: galleryToday(14, 7, 10),
      text: 'Edited $galleryReleaseLanePath',
      isError: false,
      toolActivity: ToolCall(
        callId: _signingEditCallId,
        toolName: _editToolName,
        input: _releaseLaneEditInput,
        fileChanges: const <FileChange>[
          FileChange(
            path: galleryReleaseLanePath,
            oldText: _releaseLaneBefore,
            newText: _releaseLaneAfter,
          ),
        ],
      ),
    ),
    _buildToolLine(
      at: galleryToday(14, 7, 11),
      text: 'The file $galleryReleaseLanePath has been updated',
      isError: false,
      toolActivity: const ToolOutput(
        callId: _signingEditCallId,
        text: 'The file $galleryReleaseLanePath has been updated.',
        fileDiffs: <FileDiff>[
          FileDiff(
            path: 'app/$galleryReleaseLanePath',
            kind: FileDiffKind.updated,
            patch: _releaseLanePatch,
          ),
        ],
      ),
    ),
    _buildToolLine(
      at: galleryToday(14, 7, 15),
      text: 'Ran cd ios && bundle exec fastlane ios release',
      isError: false,
      toolActivity: _buildBashCall(_secondBuildCallId, _fastlaneCommand),
    ),
    _buildToolLine(
      at: galleryToday(14, 8, 50),
      text: 'Build succeeded in 3 min 41 s',
      isError: false,
      toolActivity: const ToolOutput(
        callId: _secondBuildCallId,
        text: _passedArchiveOutput,
      ),
    ),
    _buildStepLine(
      galleryToday(14, 9),
      "Said: The build passes now. Pushing needs your approval, so I'm "
      'asking for it.',
    ),
  ],
);

final List<LogLine> galleryFailedRunLog = List<LogLine>.unmodifiable(<LogLine>[
  _buildStepLine(
    galleryYesterday(18, 28, 2),
    'Ran xcodebuild -scheme App -configuration Release',
  ),
  _buildStepLine(galleryYesterday(18, 31, 10), 'Signing App.app for Release'),
  _buildStepErrorLine(
    galleryYesterday(18, 31, 14),
    'error: No signing certificate "Apple Distribution" found',
  ),
  _buildStepErrorLine(
    galleryYesterday(18, 31, 14),
    '** ARCHIVE FAILED ** (exit code 65)',
  ),
]);
