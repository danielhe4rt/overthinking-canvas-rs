use laravel::auth::{Access, policy};
use laravel::crypt::Encrypted;
use laravel::db::Builder;
use laravel::model::{BelongsTo, Faker, HasMany, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::{Canvas, Project, Question, SpecProduct, User};

/// What a member may do in a team. The order is the order of power.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum Role {
    Member,
    Admin,
    Owner,
}

impl Role {
    /// Admins and owners manage members, invitations, projects and storage.
    pub fn can_manage(self) -> bool {
        self >= Role::Admin
    }
}

/// The tenant: every canvas, project, member and storage setting belongs to one team.
#[model(route_key = "slug")]
pub struct Team {
    pub id: i64,
    pub name: String,
    pub slug: String,
    #[default]
    pub personal: bool,
    pub owner_id: i64,
    #[serde(skip)]
    pub waifuvault_bucket: Option<Encrypted<String>>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub owner: BelongsTo<User>,
    #[has_many]
    pub members: HasMany<TeamMember>,
    #[has_many]
    pub canvases: HasMany<Canvas>,
    #[has_many]
    pub projects: HasMany<Project>,
    #[has_many]
    pub spec_products: HasMany<SpecProduct>,
}

impl Team {
    /// The role `user` holds here, or `None` when they are not a member.
    pub async fn role_of(&self, user: &User) -> laravel::Result<Option<Role>> {
        let member = self.members().filter(TeamMember::user_id.eq(user.id)).first().await?;

        Ok(member.map(|member| member.role))
    }

    /// A query for the questions on the team's canvases. A `has_many_through` would join
    /// `canvases` and let its columns overwrite the question's own `id` and timestamps.
    pub async fn questions(&self) -> laravel::Result<Builder<Question>> {
        let canvas_ids = self.canvases().pluck(Canvas::id).await?;

        Ok(Question::query().filter(Question::canvas_id.is_in(canvas_ids)))
    }

    /// The team's own WaifuVault bucket token, if an admin connected one.
    pub fn bucket(&self) -> Option<&str> {
        self.waifuvault_bucket
            .as_ref()
            .map(|bucket| bucket.as_str().trim())
            .filter(|bucket| !bucket.is_empty())
    }

    /// The last characters of the bucket token, to show which bucket is connected without
    /// showing the token.
    pub fn bucket_hint(&self) -> Option<String> {
        let bucket = self.bucket()?;
        let tail: String = bucket
            .chars()
            .rev()
            .take(4)
            .collect::<Vec<_>>()
            .into_iter()
            .rev()
            .collect();

        Some(tail)
    }
}

/// One person in one team, with the role they hold there.
#[model]
pub struct TeamMember {
    pub id: i64,
    pub team_id: i64,
    pub user_id: i64,
    pub role: Role,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub team: BelongsTo<Team>,
    #[belongs_to]
    pub user: BelongsTo<User>,
}

/// Who may do what in a team. Outsiders always get a `404`, so a slug never reveals that a team
/// exists.
pub struct TeamPolicy;

#[policy]
impl TeamPolicy {
    pub async fn view(user: &User, team: &Team) -> laravel::Result<Access> {
        let is_member = team.role_of(user).await?.is_some();

        Ok(allow_or_hide(is_member))
    }

    pub async fn manage(user: &User, team: &Team) -> laravel::Result<Access> {
        let role = team.role_of(user).await?;

        Ok(match role {
            None => Access::deny_as_not_found(),
            Some(role) if role.can_manage() => Access::allow(),
            Some(_) => Access::deny("Only admins and owners can change this."),
        })
    }

    pub async fn delete(user: &User, team: &Team) -> laravel::Result<Access> {
        let role = team.role_of(user).await?;

        Ok(match role {
            None => Access::deny_as_not_found(),
            Some(Role::Owner) if team.personal => Access::deny("A personal team cannot be deleted."),
            Some(Role::Owner) => Access::allow(),
            Some(_) => Access::deny("Only owners can delete the team."),
        })
    }
}

fn allow_or_hide(allowed: bool) -> Access {
    match allowed {
        true => Access::allow(),
        false => Access::deny_as_not_found(),
    }
}

#[factory(Team)]
pub struct TeamFactory;

impl TeamFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Team> {
        create!(Team {
            name: fake.company(),
            slug: fake.unique().slug(),
            owner: User::factory(),
        })
    }
}

#[factory(TeamMember)]
pub struct TeamMemberFactory;

impl TeamMemberFactory {
    fn definition(_fake: &mut Faker) -> impl IntoCreate<TeamMember> {
        create!(TeamMember {
            team: Team::factory(),
            user: User::factory(),
            role: Role::Member,
        })
    }
}
