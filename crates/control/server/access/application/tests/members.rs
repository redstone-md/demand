//! Managing members: removal takes effect at once, ownership and the invite chain are protected.

use super::{World, preset_rights};
use crate::access::domain::{Capability, Preset};
use crate::auth::domain::Role;

#[tokio::test]
async fn removing_a_member_blocks_their_next_request() {
    let world = World::new().await;
    let owner = world.user("Owner").await;
    let member = world.user("Member").await;
    let grant = world.join(&owner, &owner, &member, Preset::Admin).await;
    assert!(world.actor(&member).await.can(&owner.id, Capability::ServerFiles, Some("s1")));
    world.access.remove_member(&world.actor(&owner).await, &grant).await.unwrap();
    let next = world.actor(&member).await;
    assert!(next.require(&owner.id, Capability::ServerView, Some("s1")).is_err());
}

#[tokio::test]
async fn the_owner_preset_can_do_everything_the_first_owner_can() {
    let world = World::new().await;
    let first = world.user("First").await;
    let partner = world.user("Partner").await;
    let third = world.user("Third").await;
    world.join(&first, &first, &partner, Preset::Owner).await;
    let actor = world.actor(&partner).await;
    assert_eq!(actor.user.role, Role::Admin, "an Owner of the instance admin runs the instance too");
    assert!(Capability::ALL.into_iter().all(|capability| actor.can(&first.id, capability, Some("s1"))));
    // Including handing out ownership in the first owner's team.
    world.join(&partner, &first, &third, Preset::Owner).await;
    assert!(world.actor(&third).await.is_owner_of(&first.id));
}

#[tokio::test]
async fn a_co_owner_cannot_hand_out_ownership() {
    let world = World::new().await;
    let owner = world.user("Owner").await;
    let co = world.user("Co").await;
    world.join(&owner, &owner, &co, Preset::CoOwner).await;
    let refused = world.invite(&co, &owner, "x@example.com", preset_rights(Preset::Owner)).await;
    assert_eq!(refused.unwrap_err().status(), voltrs::StatusCode::FORBIDDEN);
    assert!(world.invite(&co, &owner, "y@example.com", preset_rights(Preset::Operator)).await.is_ok());
}

#[tokio::test]
async fn an_invited_owner_cannot_remove_their_inviter_or_the_first_owner() {
    let world = World::new().await;
    let first = world.user("First").await;
    let host = world.user("Host").await;
    let (inviter, invitee) = (world.user("Inviter").await, world.user("Invitee").await);
    let first_grant = world.join(&host, &host, &first, Preset::Operator).await;
    let inviter_grant = world.join(&host, &host, &inviter, Preset::Owner).await;
    let invitee_grant = world.join(&inviter, &host, &invitee, Preset::Owner).await;

    let invitee_actor = world.actor(&invitee).await;
    let up = world.access.remove_member(&invitee_actor, &inviter_grant).await.unwrap_err();
    assert_eq!(up.status(), voltrs::StatusCode::FORBIDDEN);
    assert!(world.access.update_member(&invitee_actor, &inviter_grant, preset_rights(Preset::Player)).await.is_err());
    let founder = world.access.remove_member(&invitee_actor, &first_grant).await.unwrap_err();
    assert_eq!(founder.status(), voltrs::StatusCode::FORBIDDEN);
    assert!(world.access.protection(&invitee_actor, &first.id).await.unwrap().is_some(), "admin deletion too");

    // Down the chain is fine: the inviter removes the account they invited.
    world.access.remove_member(&world.actor(&inviter).await, &invitee_grant).await.unwrap();
}
