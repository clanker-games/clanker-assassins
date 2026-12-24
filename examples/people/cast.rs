//! Who there is.

use crate::body::Build;
use crate::head::{Face, Hair};
use crate::wear::{Hat, Person, Top};

const PLAIN: Face = Face {
    jaw: 0.0, chin: 0.0, nose: 0.0, nostrils: 0.0, brow: 0.0, cheeks: 0.0, lips: 0.0, eyes: 0.0, age: 0.0,
};
const MAN: Build = Build { shoulders: 0.0, chest: 0.0, belly: 0.0, hips: 0.0, arms: 0.0, bust: 0.0 };

pub const CAST: &[Person] = &[
    // The first player.
    Person {
        name: "wren",
        face: Face { jaw: 0.3, chin: 0.5, nose: 0.1, brow: 0.7, cheeks: -0.7, ..PLAIN },
        hair: Hair::Parted,
        beard: false,
        glasses: false,
        build: Build { shoulders: 1.0, chest: 0.6, belly: -1.4, ..MAN },
        top: Top::Suit,
        hat: Hat::None,
        gloves: true,
        boots: false,
        brows: 1.0,
    },
    // The second.
    Person {
        name: "sable",
        face: Face { jaw: -1.1, chin: -0.9, nose: -0.5, nostrils: -0.7, brow: -1.4, cheeks: -0.3, lips: 1.2, eyes: 0.9, age: 0.0 },
        hair: Hair::Knot,
        beard: false,
        glasses: false,
        build: Build { shoulders: -2.8, chest: -1.6, belly: -2.4, hips: 0.6, arms: -1.1, bust: 0.6 },
        top: Top::Knit,
        hat: Hat::None,
        gloves: true,
        boots: true,
        brows: 0.7,
    },
    Person {
        name: "guard",
        face: Face { jaw: 0.7, chin: 0.2, nose: 0.3, nostrils: 0.6, brow: 0.6, cheeks: 0.2, ..PLAIN },
        hair: Hair::Crop,
        beard: false,
        glasses: false,
        build: Build { shoulders: 1.0, chest: 0.8, ..MAN },
        top: Top::Guard,
        hat: Hat::Cap,
        gloves: false,
        boots: true,
        brows: 1.2,
    },
    Person {
        name: "heavy",
        face: Face { jaw: 1.0, chin: 0.6, nose: 0.2, nostrils: 0.8, brow: 1.0, cheeks: 0.0, ..PLAIN },
        hair: Hair::Crop,
        beard: false,
        glasses: false,
        build: Build { shoulders: 2.4, chest: 1.8, belly: 0.8, hips: 0.8, arms: 0.9, bust: 0.0 },
        top: Top::Heavy,
        hat: Hat::Helmet,
        gloves: true,
        boots: true,
        brows: 1.2,
    },
    // A mark: an older man who eats well.
    Person {
        name: "mark",
        face: Face { jaw: 0.6, chin: -0.2, nose: 0.9, nostrils: 0.9, brow: 0.3, cheeks: 0.9, lips: -0.4, eyes: -0.4, age: 1.0 },
        hair: Hair::Back,
        beard: true,
        glasses: false,
        build: Build { shoulders: 0.4, chest: 1.0, belly: 4.6, hips: 1.0, arms: 0.5, bust: 0.0 },
        top: Top::Blazer,
        hat: Hat::None,
        gloves: false,
        boots: false,
        brows: 1.3,
    },
    Person {
        name: "clerk",
        face: Face { jaw: -0.4, chin: 0.0, nose: 0.5, nostrils: -0.2, brow: -0.3, cheeks: -0.1, lips: 0.2, eyes: 0.4, age: 0.2 },
        hair: Hair::Crop,
        beard: false,
        glasses: true,
        build: Build { shoulders: -0.8, belly: 0.2, ..MAN },
        top: Top::Shirt,
        hat: Hat::None,
        gloves: false,
        boots: false,
        brows: 0.9,
    },
    Person {
        name: "guest",
        face: Face { jaw: -1.3, chin: -0.5, nose: -0.3, nostrils: -0.5, brow: -1.2, cheeks: 0.4, lips: 0.9, eyes: 0.7, age: 0.0 },
        hair: Hair::Bob,
        beard: false,
        glasses: false,
        build: Build { shoulders: -2.8, chest: -1.4, belly: -1.8, hips: 1.0, arms: -1.0, bust: 0.7 },
        top: Top::Blazer,
        hat: Hat::None,
        gloves: false,
        boots: false,
        brows: 0.65,
    },
];
