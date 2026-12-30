use agon_modules::devices::{
    EndpointSecret, FrontDoor, LinkNetworkChoice, LinkPoint, NodeError,
    open_front_door,
};

pub fn open_own_door() -> Result<FrontDoor, NodeError> {
    open_front_door(LinkNetworkChoice::ThisComputer, None)
}

pub fn open_point(secret: &EndpointSecret) -> Result<LinkPoint, NodeError> {
    let front_door = open_own_door()?;
    Ok(LinkPoint::open(&front_door, secret)?)
}
