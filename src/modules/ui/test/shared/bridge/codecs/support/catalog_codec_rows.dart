import 'package:agent_orchestration/shared/bridge/codecs/catalog_views.dart';

import '../../support/random_catalog_json.dart';
import 'codec_rows.dart';

const List<EncodableRow> catalogConstructorRows = <EncodableRow>[
  EncodableRow(
    typeName: 'workspace_view',
    buildJson: randomWorkspaceViewJson,
    decode: WorkspaceView.fromJson,
  ),
  EncodableRow(
    typeName: 'project_view',
    buildJson: randomProjectViewJson,
    decode: ProjectView.fromJson,
  ),
  EncodableRow(
    typeName: 'runner_summary',
    buildJson: randomRunnerSummaryJson,
    decode: RunnerSummary.fromJson,
  ),
  EncodableRow(
    typeName: 'runner_view',
    buildJson: randomRunnerViewJson,
    decode: RunnerView.fromJson,
  ),
  EncodableRow(
    typeName: 'place_offer',
    buildJson: randomPlaceOfferJson,
    decode: PlaceOffer.fromJson,
  ),
];

const List<EncodableRow> catalogEncodableRows = <EncodableRow>[
  EncodableRow(
    typeName: 'device_view',
    buildJson: randomDeviceViewJson,
    decode: DeviceView.fromJson,
  ),
  EncodableRow(
    typeName: 'runners_view',
    buildJson: randomRunnersViewJson,
    decode: RunnersView.fromJson,
  ),
];
