use crate::errors::SimulationError;
use crate::ev::ChargeProfile;
use rustc_hash::FxHashMap;
use uuid::Uuid;

///
/// A list of charge profiles including a mapping of charge profile ID to charge profile objects.
///
#[derive(Debug, Default, Clone)]
pub struct ChargeProfileList {
    charge_profiles: Vec<ChargeProfile>,
    charge_profile_map: FxHashMap<Uuid, usize>,
}

impl ChargeProfileList {
    ///
    /// Create a new list of charge profiles.
    ///
    pub fn new(charge_profiles: Vec<ChargeProfile>) -> Self {
        let charge_profile_map = charge_profiles
            .iter()
            .enumerate()
            .map(|(i, c)| (c.id, i))
            .collect();

        Self {
            charge_profiles,
            charge_profile_map,
        }
    }

    ///
    /// Fetch a charge profile from the list using its ID.
    ///
    pub fn get_charge_profile(&self, id: &Uuid) -> Result<&ChargeProfile, SimulationError> {
        self.charge_profile_map
            .get(id)
            .map(|&idx| &self.charge_profiles[idx])
            .ok_or_else(|| SimulationError::InvalidChargeProfileId(id.to_string()))
    }

    ///
    /// Fetch a charge profile from the list using its name.
    ///
    pub fn get_id_by_name(&self, name: &str) -> Result<Uuid, SimulationError> {
        self.charge_profiles
            .iter()
            .find(|c| c.name == name)
            .map(|c| c.id)
            .ok_or_else(|| SimulationError::InvalidChargeProfileName(name.to_owned()))
    }

    ///
    /// Fetch all charge profile IDs, in the order the profiles were added.
    ///
    pub fn all_ids(&self) -> Vec<Uuid> {
        self.charge_profiles.iter().map(|c| c.id).collect()
    }
}

impl FromIterator<ChargeProfile> for ChargeProfileList {
    fn from_iter<I: IntoIterator<Item = ChargeProfile>>(iter: I) -> Self {
        Self::new(iter.into_iter().collect())
    }
}

impl Extend<ChargeProfile> for ChargeProfileList {
    fn extend<I: IntoIterator<Item = ChargeProfile>>(&mut self, iter: I) {
        for profile in iter {
            let idx = self.charge_profiles.len();
            self.charge_profile_map.insert(profile.id, idx);
            self.charge_profiles.push(profile);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn profile(name: &str) -> ChargeProfile {
        ChargeProfile::new(name, Vec::new(), 60.0)
    }

    #[test]
    fn test_all_ids_follows_insertion_order() {
        let initial: Vec<ChargeProfile> = (0..10).map(|i| profile(&i.to_string())).collect();
        let mut expected: Vec<Uuid> = initial.iter().map(|p| p.id).collect();
        let mut list = ChargeProfileList::new(initial);

        let extra = profile("extra");
        expected.push(extra.id);
        list.extend([extra]);

        assert_eq!(list.all_ids(), expected);
    }
}
