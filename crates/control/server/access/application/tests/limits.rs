//! What members cannot do with the access they hold: exceed it, upgrade themselves, or make lasting admins.

use super::{World, preset_rights, token};
use crate::access::domain::{Capability, Preset, Rights, Scope};

fn custom(capabilities: &[Capability], scope: Scope) -> Rights {
    Rights { preset: Preset::Custom, capabilities: capabilities.to_vec(), scope }
}

fn servers(ids: &[&str]) -> Scope {
    Scope::Servers { ids: ids.iter().map(|id| (*id).to_owned()).collect() }
}

#[tokio::test]
async fn a_delegated_admin_cannot_change_roles_or_delete_accounts() {
    let world = World::new().await;
    let first = world.user("First").await;
    let partner = world.user("Partner").await;
    let stranger = world.user("Stranger").await;
    world.join(&first, &first, &partner, Preset::Owner).await;
    let partner = world.actor(&partner).await;
    assert!(partner.is_admin() && !partner.is_stored_admin());
    let refused = world.access.may_administer(&partner, &stranger.id).await.unwrap_err();
    assert_eq!(refused.status(), voltrs::StatusCode::FORBIDDEN);
    world.access.may_administer(&world.actor(&first).await, &stranger.id).await.unwrap();
}

#[tokio::test]
async fn a_member_hands_out_only_what_they_hold() {
    let world = World::new().await;
    let owner = world.user("Owner").await;
    let manager = world.user("Manager").await;
    let held = [Capability::ServerView, Capability::ServerPower, Capability::MembersManage];
    let issued = world.invite(&owner, &owner, &manager.email, custom(&held, servers(&["s1"]))).await.unwrap();
    world.access.accept(token(&issued), &manager).await.unwrap();

    let forbidden = voltrs::StatusCode::FORBIDDEN;
    let console = world.invite(&manager, &owner, "a@example.com", preset_rights(Preset::Operator)).await;
    assert_eq!(console.unwrap_err().status(), forbidden, "a capability the manager lacks");
    let everywhere = world.invite(&manager, &owner, "b@example.com", preset_rights(Preset::Player)).await;
    assert_eq!(everywhere.unwrap_err().status(), forbidden, "servers outside the manager's scope");
    let player = custom(&[Capability::ServerView, Capability::ServerPower], servers(&["s1"]));
    let own = world.invite(&manager, &owner, &manager.email, player.clone()).await;
    assert!(own.is_err(), "a self-invite would replace the manager's own access");
    world.invite(&manager, &owner, "c@example.com", player).await.unwrap();
}

#[tokio::test]
async fn a_member_cannot_invite_themselves_or_overwrite_a_grant() {
    let world = World::new().await;
    let owner = world.user("Owner").await;
    let member = world.user("Member").await;
    let first = world.invite(&owner, &owner, &member.email, preset_rights(Preset::Player)).await.unwrap();
    let second = world.invite(&owner, &owner, &member.email, preset_rights(Preset::Admin)).await.unwrap();
    world.access.accept(token(&first), &member).await.unwrap();

    // A second link for the same team does not replace the access the member already has.
    let overwrite = world.access.accept(token(&second), &member).await.unwrap_err();
    assert_eq!(overwrite.status(), voltrs::StatusCode::CONFLICT);
    assert_eq!(world.actor(&member).await.grant_from(&owner.id).unwrap().rights.preset, Preset::Player);
    // Nor can anyone send a new invite to an existing member, the member included.
    assert!(world.invite(&owner, &owner, &member.email, preset_rights(Preset::Admin)).await.is_err());
}

#[tokio::test]
async fn an_unverified_account_cannot_accept_an_invite() {
    let world = World::new().await;
    let owner = world.user("Owner").await;
    let unverified = world.accounts.create("Late", "late@example.com", false, None, None).await.unwrap();
    let issued = world.invite(&owner, &owner, &unverified.email, preset_rights(Preset::Player)).await.unwrap();
    assert!(world.access.accept(token(&issued), &unverified).await.is_err());
}
