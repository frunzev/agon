import 'branching_node_shapes.dart';
import 'link_node_shapes.dart';
import 'node_shapes.dart';

const List<NodeShape> everyNodeShape = <NodeShape>[
  ...nodeShapes,
  ...linkNodeShapes,
  ...branchingNodeShapes,
];
