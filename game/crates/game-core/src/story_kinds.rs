//! The fights, places and skies the three stories are made of.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fight {
    /// One animal that is not itself.
    Wolf,
    /// A hunter's test of strength, only if the player wanted it.
    Duel,
    Night,
    /// Robbers dressed up as soldiers, and the same ones with horns.
    Cloaks,
    Horns,
    /// The big boar of the caravan, not itself.
    Mochi,
    /// Cold wolves with black eyes.
    Eyes,
    /// The old tree, woken by pain.
    Tree,
    /// Small shadows that follow whoever comes down the stairs.
    Shades,
    /// The one from the past life.
    Shadow,
    /// A contest in the city, where whoever falls gets up to clap.
    Tourney,
    /// The stone knights of the temple.
    Statues,
    /// The suit of armour with nobody in it.
    Armor,
    /// The guard of the palace, who would rather have soup.
    Guards,
    /// Cold drafts from the gate.
    Chills,
    /// Sixty years of frost on a chair.
    Frost,
    /// Things that nobody remembers, looking for somebody to ask.
    Forgotten,
    /// A large white nothing that would rather forget.
    Blank,
    /// Large stamps on foot, true to a very old rule.
    Stamps,
    /// The great scale, which has carried everything alone.
    Scale,
}

/// Where the hero of the story lives or wakes up.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ground {
    Temple,
    /// The dark place behind the second door.
    Pool,
    Forest,
    Village,
    Den,
    /// The hill between the village and the woods.
    Shrine,
    /// Where two roads cross: the caravan and its auction.
    Fair,
    /// Deep in the woods, where the old tree sleeps.
    Woods,
    /// In front of the door in the north.
    Ruins,
    /// Down the stairs, where two rows of chairs face each other.
    Hall,
    /// A small room somebody lived in.
    Room,
    /// At the very bottom, a round door.
    Deep,
    /// The river between two cities, and half a bridge.
    Bridge,
    /// Inside the white walls.
    City,
    /// Inside the black towers.
    Castle,
    /// The great gate under both of them.
    Gate,
    /// A small room without windows, and a hundred candles.
    Candles,
    /// The mountain in the north, under the crack in the sky.
    Summit,
    /// Behind the door: a level crossing where it is always that evening.
    Crossing,
}

/// Which light the world is in.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Sky {
    #[default]
    Day,
    Dusk,
    Night,
    /// Between two lives.
    Temple,
}
