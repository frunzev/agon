use crate::devices::shared::{ServerGroup, ServerMember};

pub const MOST_FORMER_SERVERS: usize = 16;

#[must_use]
pub fn note_former_servers(
    former: Vec<ServerMember>,
    left: &ServerGroup,
    followed: &ServerGroup,
) -> Vec<ServerMember> {
    let mut noted = former;
    for member in &left.members {
        let device_id = &member.membership.device_id;
        let earlier = noted
            .iter_mut()
            .find(|known| &known.membership.device_id == device_id);
        match earlier {
            Some(earlier) => earlier.clone_from(member),
            None => noted.push(member.clone()),
        }
    }
    noted.retain(|member| {
        let device_id = &member.membership.device_id;
        followed.find_member_of_device(device_id).is_none()
    });
    noted.truncate(MOST_FORMER_SERVERS);
    noted
}
