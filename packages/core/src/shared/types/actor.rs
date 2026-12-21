use uuid::Uuid;

/// An account, by its id in `auth.users`.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct UserId(pub Uuid);

/// The signed-in caller of a use case.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Actor {
    pub user_id: UserId,
    /// Managers and administrators look after the shared library: they scan it and change any
    /// track. Everyone else changes the tracks they uploaded.
    pub manages_library: bool,
}
