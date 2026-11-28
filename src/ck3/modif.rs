use std::fmt::{Display, Formatter};

use bitflags::bitflags;

use crate::{ck3::tables::modifs::lookup_modif, modif};

bitflags! {
    // LAST UPDATED CK3 1.21.0.3
    // Taken from the game's `modifers.log`
    // Remember to update the display_fmt functions when ModifKindsCk3 changes.
    #[derive(Debug, Copy, Clone)]
    #[rustfmt::skip]
    pub struct ModifKinds: u32 {
        const Character  = 1<<0;
        const Province   = 1<<3;
        const County     = 1<<5;
        const Terrain    = 1<<6;
        const Culture    = 1<<7;
        const Scheme     = 1<<8;
        const TravelPlan = 1<<9;
        const TradeRoute = 1<<10;
        const TradeMarket = 1<<11;
        const Road = 1<<12;
        const HoldingType = 1<<13;
        const Republic = 1<<14;
        const Mansion = 1<<15;
        const TradeMonopoly = 1<<16;
        const TradeLeague = 1<<17;
        const PatricianFamily = 1<<18;
        const MerchantCompany = 1<<19;
        const BuildingNeed = 1<<20;
        const RepublicLaw = 1<<21;
        const RepublicAdministration = 1<<22;
        const LandedTitle = 1<<23;
    }
}

impl modif::ModifKinds for ModifKinds {
    fn lookup_modif(
        name: &crate::Token,
        data: &crate::Everything,
        warn: Option<crate::Severity>,
    ) -> Option<Self> {
        lookup_modif(name, data, warn)
    }
}

impl Display for ModifKinds {
    fn fmt(&self, f: &mut Formatter) -> Result<(), std::fmt::Error> {
        let mut vec = Vec::new();
        if self.contains(ModifKinds::Character) {
            vec.push("character");
        }
        if self.contains(ModifKinds::Province) {
            vec.push("province");
        }
        if self.contains(ModifKinds::County) {
            vec.push("county");
        }
        if self.contains(ModifKinds::Terrain) {
            vec.push("terrain");
        }
        if self.contains(ModifKinds::Culture) {
            vec.push("culture");
        }
        if self.contains(ModifKinds::Scheme) {
            vec.push("scheme");
        }
        if self.contains(ModifKinds::TravelPlan) {
            vec.push("travel plan");
        }
        if self.contains(ModifKinds::TradeRoute) {
            vec.push("trade route");
        }
        if self.contains(ModifKinds::TradeMarket) {
            vec.push("trade market");
        }
        if self.contains(ModifKinds::Road) {
            vec.push("road");
        }
        if self.contains(ModifKinds::HoldingType) {
            vec.push("holding type");
        }
        if self.contains(ModifKinds::Republic) {
            vec.push("republic");
        }
        if self.contains(ModifKinds::Mansion) {
            vec.push("mansion");
        }
        if self.contains(ModifKinds::TradeMonopoly) {
            vec.push("trade monopoly");
        }
        if self.contains(ModifKinds::TradeLeague) {
            vec.push("trade league");
        }
        if self.contains(ModifKinds::PatricianFamily) {
            vec.push("patrician family");
        }
        if self.contains(ModifKinds::MerchantCompany) {
            vec.push("merchant company");
        }
        if self.contains(ModifKinds::BuildingNeed) {
            vec.push("building need");
        }
        if self.contains(ModifKinds::RepublicLaw) {
            vec.push("republic law");
        }
        if self.contains(ModifKinds::RepublicAdministration) {
            vec.push("republic administration");
        }
        if self.contains(ModifKinds::LandedTitle) {
            vec.push("landed title");
        }
        write!(f, "{}", vec.join(", "))
    }
}
