//! Invite links: registering, attaching, binding to the address, single use, expiry, revocation and
//! invite-only sign-up.

use super::{World, preset_rights, token};
use crate::access::domain::{Capability, Preset};
use crate::auth::application::secrets::digest;
use crate::mail::Lang;

#[tokio::test]
async fn an_invite_registers_a_new_account_with_the_grant() {
    let world = World::new().await;
    let owner = world.user("Owner").await;
    let issued = world.invite(&owner, &owner, "Friend@Example.com", preset_rights(Preset::Operator)).await.unwrap();
    let friend = world.access.register(token(&issued), "Friend", "correct horse".into()).await.unwrap();
    assert_eq!(friend.email, "friend@example.com");
    assert!(friend.email_verified, "the link reached the address");
    let actor = world.actor(&friend).await;
    assert!(actor.can(&owner.id, Capability::ServerConsole, Some("s1")));
    assert!(!actor.can(&owner.id, Capability::ServerSettings, Some("s1")));
}

#[tokio::test]
async fn an_invite_for_an_existing_email_attaches_the_grant_after_sign_in() {
    let world = World::new().await;
    let owner = world.user("Owner").await;
    let existing = world.user("Existing").await;
    let issued = world.invite(&owner, &owner, &existing.email, preset_rights(Preset::Player)).await.unwrap();
    // Registering again with the address is refused; signing in and accepting attaches the grant.
    assert!(world.access.register(token(&issued), "Copy", "correct horse".into()).await.is_err());
    world.access.accept(token(&issued), &existing).await.unwrap();
    assert!(world.actor(&existing).await.can(&owner.id, Capability::ServerPower, Some("s1")));
}

#[tokio::test]
async fn an_invite_link_works_once_expires_and_can_be_revoked() {
    let world = World::new().await;
    let owner = world.user("Owner").await;
    let (first, second) = (world.user("First").await, world.user("Second").await);

    let used = world.invite(&owner, &owner, "first@example.com", preset_rights(Preset::Player)).await.unwrap();
    world.access.accept(token(&used), &first).await.unwrap();
    assert!(world.access.accept(token(&used), &first).await.is_err(), "a second use");

    let expired = world.invite(&owner, &owner, "second@example.com", preset_rights(Preset::Player)).await.unwrap();
    world.stores.invites.rotate(&expired.invite.id, &digest(token(&expired)), 0).await.unwrap();
    assert!(world.access.preview(token(&expired)).await.unwrap().is_none());
    assert!(world.access.accept(token(&expired), &second).await.is_err(), "an expired link");

    let revoked = world.invite(&owner, &owner, "second@example.com", preset_rights(Preset::Player)).await.unwrap();
    world.access.revoke(&world.actor(&owner).await, &revoked.invite.id).await.unwrap();
    assert!(world.access.accept(token(&revoked), &second).await.is_err(), "a revoked link");
    assert!(world.actor(&second).await.grant_from(&owner.id).is_none());
}

#[tokio::test]
async fn another_signed_in_account_cannot_accept_an_invite() {
    let world = World::new().await;
    let owner = world.user("Owner").await;
    let (invited, other) = (world.user("Invited").await, world.user("Other").await);
    let issued = world.invite(&owner, &owner, &invited.email, preset_rights(Preset::Admin)).await.unwrap();
    let refused = world.access.accept(token(&issued), &other).await.unwrap_err();
    assert_eq!(refused.status(), voltrs::StatusCode::FORBIDDEN);
    assert!(refused.message().contains("i…@example.com"), "{}", refused.message());
    assert!(world.actor(&other).await.grant_from(&owner.id).is_none());
    // The refusal does not spend the link: the invited account still accepts it.
    world.access.accept(token(&issued), &invited).await.unwrap();
}

#[tokio::test]
async fn sign_up_without_an_invite_is_refused_in_invite_only_mode() {
    let world = World::new().await;
    // The first account sets the instance up, so it may always register.
    world.accounts.register("Admin", "admin@example.com", "correct horse".into(), Lang::En).await.unwrap();
    let refused = world.accounts.register("Stranger", "stranger@example.com", "correct horse".into(), Lang::En).await;
    assert_eq!(refused.unwrap_err().status(), voltrs::StatusCode::FORBIDDEN);
}
