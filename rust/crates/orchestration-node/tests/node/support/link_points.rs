use orchestration_node::link_network::open_front_door;
use orchestration_node::link_point::LinkPoint;
use orchestration_node::node_configuration::LinkNetworkChoice;
use orchestration_node::node_error::NodeError;
use orchestration_p2p::endpoint_secret::EndpointSecret;
use orchestration_p2p::front_door::FrontDoor;
use orchestration_p2p::surroundings::NetworkReach;

pub fn open_own_door() -> Result<FrontDoor, NodeError> {
    open_front_door(
        LinkNetworkChoice::ThisComputer,
        None,
        NetworkReach::AnyNetwork,
    )
}

pub fn open_point(secret: &EndpointSecret) -> Result<LinkPoint, NodeError> {
    let front_door = open_own_door()?;
    Ok(LinkPoint::open(&front_door, secret)?)
}
