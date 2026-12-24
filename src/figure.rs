//! People: the bones of a figure, and how it stands, walks, crouches and aims.
//! The skins over them are `assets/people/*.puppet`, which `examples/people` sculpts.

use engine::prelude::*;

/// Units of the scene a centimeter: 8 units a meter.
pub const CM: f32 = 0.08;

/// A bone as it is sculpted: its name, the place it turns about and where it ends,
/// in centimeters from the floor between the feet, x ahead, y right and z up.
#[derive(Clone, Copy, Debug)]
pub struct Bone {
    pub name: &'static str,
    pub at: Vec3,
    pub end: Vec3,
}

const fn bone(name: &'static str, at: Vec3, end: Vec3) -> Bone {
    Bone { name, at, end }
}

pub const HIPS: usize = 0;
pub const SPINE: usize = 1;
pub const CHEST: usize = 2;
pub const NECK: usize = 3;
pub const HEAD: usize = 4;
/// The left arm's three bones, then the right's, then each leg's three.
pub const ARMS: [usize; 2] = [5, 8];
pub const LEGS: [usize; 2] = [11, 14];
/// The fingers of the left hand and of the right, at the knuckles and past them.
pub const FINGERS: [usize; 2] = [17, 19];
pub const BONES: usize = 21;

/// The bones as the skins have them, the arms a little out from the sides.
pub const REST: [Bone; BONES] = [
    bone("hips", vec3(0.0, 0.0, 96.0), vec3(0.0, 0.0, 108.0)),
    bone("spine", vec3(0.0, 0.0, 108.0), vec3(-0.5, 0.0, 123.0)),
    bone("chest", vec3(-0.5, 0.0, 123.0), vec3(-2.0, 0.0, 149.0)),
    bone("neck", vec3(-2.0, 0.0, 149.0), vec3(-1.0, 0.0, 160.0)),
    bone("head", vec3(-1.0, 0.0, 160.0), vec3(-1.0, 0.0, 181.0)),
    bone("arm_l", vec3(-1.0, -18.0, 143.0), vec3(-1.6, -33.6, 119.0)),
    bone("fore_l", vec3(-1.6, -33.6, 119.0), vec3(1.6, -45.2, 97.0)),
    bone("hand_l", vec3(1.6, -45.2, 97.0), vec3(3.4, -51.5, 83.5)),
    bone("arm_r", vec3(-1.0, 18.0, 143.0), vec3(-1.6, 33.6, 119.0)),
    bone("fore_r", vec3(-1.6, 33.6, 119.0), vec3(1.6, 45.2, 97.0)),
    bone("hand_r", vec3(1.6, 45.2, 97.0), vec3(3.4, 51.5, 83.5)),
    bone("thigh_l", vec3(0.0, -9.0, 92.0), vec3(1.0, -10.4, 50.0)),
    bone("shin_l", vec3(1.0, -10.4, 50.0), vec3(-1.5, -11.4, 9.0)),
    bone("foot_l", vec3(-1.5, -11.4, 9.0), vec3(12.0, -13.0, 3.0)),
    bone("thigh_r", vec3(0.0, 9.0, 92.0), vec3(1.0, 10.4, 50.0)),
    bone("shin_r", vec3(1.0, 10.4, 50.0), vec3(-1.5, 11.4, 9.0)),
    bone("foot_r", vec3(-1.5, 11.4, 9.0), vec3(12.0, 13.0, 3.0)),
    bone("fingers_l", vec3(2.7, -49.0, 88.9), vec3(3.1, -49.8, 85.3)),
    bone("tips_l", vec3(3.1, -49.8, 85.3), vec3(3.7, -49.2, 81.4)),
    bone("fingers_r", vec3(2.7, 49.0, 88.9), vec3(3.1, 49.8, 85.3)),
    bone("tips_r", vec3(3.1, 49.8, 85.3), vec3(3.7, 49.2, 81.4)),
];

/// Every bone as it was sculpted.
pub fn rest() -> Vec<Joint> {
    REST.iter().map(|bone| Joint::rest(bone.at * CM)).collect()
}

/// How a figure stands: everything its pose is made from. Lengths in it are
/// centimeters and turns radians.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stance {
    /// The way it faces, as a 2D angle seen from above.
    pub heading: f32,
    /// How far through a stride it is, in strides, and how fast it goes over the
    /// ground, in meters a second. `along` is the way it goes as seen from its
    /// heading, 0 ahead.
    pub stride: f32,
    pub speed: f32,
    pub along: f32,
    /// 0 upright, 1 crouched.
    pub crouch: f32,
    /// How far its arms are raised to aim, 0 to 1, and how far up it aims.
    pub aim: f32,
    pub pitch: f32,
    /// What it holds.
    pub hold: Hold,
    /// How far it has fallen, 0 standing and 1 on the ground, and the way it
    /// fell, 1 on its face and -1 on its back.
    pub fall: f32,
    pub onto: f32,
    /// How far an arm is out to work at something ahead: a lock, a body, a neck.
    pub reach: f32,
    /// How far up its hands are, for one who gives up.
    pub hands_up: f32,
    /// How far the head turns from the heading, for one who looks round.
    pub look: f32,
    /// A clock of its own, in seconds, to breathe by.
    pub clock: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hold {
    Nothing,
    Pistol,
    Rifle,
}

impl Stance {
    pub const STILL: Stance = Stance {
        heading: 0.0,
        stride: 0.0,
        speed: 0.0,
        along: 0.0,
        crouch: 0.0,
        aim: 0.0,
        pitch: 0.0,
        hold: Hold::Nothing,
        fall: 0.0,
        onto: 1.0,
        reach: 0.0,
        hands_up: 0.0,
        look: 0.0,
        clock: 0.0,
    };
}

/// How far a stride of both feet takes one who goes `speed` meters a second, in
/// meters: add the way gone over this to [`Stance::stride`].
pub fn stride_length(speed: f32) -> f32 {
    0.75 + speed.clamp(0.0, 6.5) * 0.36
}

fn cross(a: Vec3, b: Vec3) -> Vec3 {
    vec3(a.y * b.z - a.z * b.y, a.z * b.x - a.x * b.z, a.x * b.y - a.y * b.x)
}

fn unit(a: Vec3) -> Vec3 {
    let long = a.length();
    if long > 1e-6 { a * (1.0 / long) } else { vec3(0.0, 0.0, 1.0) }
}

pub fn ease(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn mix(a: Vec3, b: Vec3, t: f32) -> Vec3 {
    a + (b - a) * t
}

/// The turn that takes the way `from` to `to`, and of what is left the side `side`
/// as near to `aside` as it goes.
fn turn_onto((from, side): (Vec3, Vec3), (to, aside): (Vec3, Vec3)) -> Turn3 {
    let frame = |way: Vec3, side: Vec3| {
        let way = unit(way);
        let side = unit(side - way * way.dot(side));
        [way, side, cross(way, side)]
    };
    let (a, b) = (frame(from, side), frame(to, aside));
    // The rows of b's axes times a's.
    let cell = |r: usize, c: usize| {
        let pick = |v: Vec3, k: usize| f64::from([v.x, v.y, v.z][k]);
        (0..3).map(|k| pick(b[k], r) * pick(a[k], c)).sum::<f64>()
    };
    let m: [[f64; 3]; 3] = std::array::from_fn(|r| std::array::from_fn(|c| cell(r, c)));
    // Its quaternion, by the greatest of the four numbers.
    let trace = m[0][0] + m[1][1] + m[2][2];
    if trace > 0.0 {
        let s = (trace + 1.0).max(1e-12).sqrt() * 2.0;
        return Turn3::new((m[2][1] - m[1][2]) / s, (m[0][2] - m[2][0]) / s, (m[1][0] - m[0][1]) / s, s / 4.0);
    }
    let (i, j, k) = if m[0][0] >= m[1][1] && m[0][0] >= m[2][2] {
        (0, 1, 2)
    } else if m[1][1] >= m[2][2] {
        (1, 2, 0)
    } else {
        (2, 0, 1)
    };
    let s = (1.0 + m[i][i] - m[j][j] - m[k][k]).max(1e-12).sqrt() * 2.0;
    let mut q = [0.0; 3];
    q[i] = s / 4.0;
    q[j] = (m[j][i] + m[i][j]) / s;
    q[k] = (m[k][i] + m[i][k]) / s;
    Turn3::new(q[0], q[1], q[2], (m[k][j] - m[j][k]) / s)
}

/// The middle joint of a limb from `a` that reaches for `b`, bent toward `pole`,
/// and where the limb ends: at `b`, or as far as it goes.
fn bend(a: Vec3, b: Vec3, upper: f32, lower: f32, pole: Vec3) -> (Vec3, Vec3) {
    let way = b - a;
    let far = way.length().clamp((upper - lower).abs() + 1.0, (upper + lower) * 0.998);
    let ahead = unit(way);
    let along = ((far * far + upper * upper - lower * lower) / (2.0 * far)).clamp(-upper, upper);
    let aside = (upper * upper - along * along).max(0.0).sqrt();
    let bent = unit(pole - ahead * pole.dot(ahead));
    (a + ahead * along + bent * aside, a + ahead * far)
}

const AHEAD: Vec3 = vec3(1.0, 0.0, 0.0);
const UP: Vec3 = vec3(0.0, 0.0, 1.0);
const RIGHT: Vec3 = vec3(0.0, 1.0, 0.0);

/// A pose: a joint a bone, from the figure's own place, and where what the right
/// hand holds is held.
#[derive(Clone, Debug)]
pub struct Pose {
    pub joints: Vec<Joint>,
    pub grip: Joint,
}

/// Where a foot is in its stride and how far it tips, its toe up over 0.
fn step_of(part: f32, half: f32, duty: f32, lift: f32) -> (f32, f32, f32) {
    let part = part.rem_euclid(1.0);
    if part < duty {
        let t = part / duty;
        // The heel comes down first and leaves first.
        let tip = 0.32 * (1.0 - ease(t / 0.18)) - 0.55 * ease((t - 0.62) / 0.38);
        (half - 2.0 * half * t, 7.0 * ease((t - 0.6) / 0.4), tip)
    } else {
        let t = (part - duty) / (1.0 - duty);
        let (up, _) = trig::sin_cos(t * std::f32::consts::PI);
        (-half + 2.0 * half * ease(t), 7.0 * (1.0 - ease(t * 1.6)) + up * lift, -0.55 + 0.87 * ease(t))
    }
}

/// The bones of a figure that stands as `s` says.
pub fn pose(s: &Stance) -> Pose {
    // One who falls goes at the knees first, where they stood.
    let give = ease(s.fall * 2.2);
    let s = &Stance {
        crouch: s.crouch.max(give),
        speed: s.speed * (1.0 - give),
        aim: s.aim * (1.0 - give),
        ..*s
    };
    let going = (s.speed / 1.3).clamp(0.0, 1.0);
    let run = ((s.speed - 2.2) / 2.6).clamp(0.0, 1.0);
    let crouch = ease(s.crouch);
    let (breath, _) = trig::sin_cos(s.clock * 1.7);
    let (along_sin, along_cos) = trig::sin_cos(s.along);
    let tau = std::f32::consts::TAU;

    // The feet: where each comes down and goes up, for how fast it goes.
    let duty = 0.62 - 0.24 * run;
    let half = stride_length(s.speed) * 100.0 * duty / 2.0 * going;
    let lift = (6.0 + 22.0 * run) * going;
    let sway_at = s.stride * tau;
    let (sway, _) = trig::sin_cos(sway_at + 0.4);
    let (bob, _) = trig::sin_cos(sway_at * 2.0 + 0.9);

    // The trunk: over the feet, lower as it crouches, leaning the way it goes.
    let lean = 0.03 + 0.06 * going + 0.2 * run + 0.44 * crouch;
    let drop = 1.5 + going * 2.6 + run * 4.0 + 33.0 * crouch;
    let hips_at = vec3(
        -9.0 * crouch - 1.0 + along_cos * run * 2.0,
        sway * 1.6 * going,
        96.0 - drop + bob * (1.2 * going + 1.8 * run),
    );
    let twist = sway * 0.10 * going * (1.0 - s.aim * 0.7);
    let hips = Turn3::about_z(twist) * Turn3::about(RIGHT, lean * 0.5);
    let ribs = Turn3::about_z(-twist * 1.3 + s.aim * 0.0)
        * Turn3::about(RIGHT, lean * (1.0 - 0.25 * s.aim) + breath * 0.008);
    let middle = Turn3::about_z(-twist * 0.2) * Turn3::about(RIGHT, lean * 0.8);
    let rest = |bone: usize| REST[bone].at;
    let spine_at = hips_at + hips.apply(rest(SPINE) - rest(HIPS));
    let chest_at = spine_at + middle.apply(rest(CHEST) - rest(SPINE));
    let neck_at = chest_at + ribs.apply(rest(NECK) - rest(CHEST));
    // The head stays level and looks where it aims.
    let nod = lean * 0.25 - s.pitch * (0.35 + 0.65 * s.aim);
    let neck = Turn3::about_z(s.look * 0.45) * Turn3::about(RIGHT, lean * 0.55 + nod * 0.4);
    let head = Turn3::about_z(s.look) * Turn3::about(RIGHT, nod);
    // Down to the sights of a rifle.
    let cheek = if s.hold == Hold::Rifle { ease(s.aim) } else { 0.0 };
    let neck = neck * Turn3::about(RIGHT, 0.3 * cheek) * Turn3::about(AHEAD, -0.16 * cheek);
    let head = head * Turn3::about(AHEAD, -0.24 * cheek);
    let head_at = neck_at + neck.apply(rest(HEAD) - rest(NECK));

    let mut joints = vec![Joint::rest(Vec3::ZERO); BONES];
    joints[HIPS] = Joint::new(hips_at, hips);
    joints[SPINE] = Joint::new(spine_at, middle);
    joints[CHEST] = Joint::new(chest_at, ribs);
    joints[NECK] = Joint::new(neck_at, neck);
    joints[HEAD] = Joint::new(head_at, head);

    for (k, first) in LEGS.into_iter().enumerate() {
        let side = if k == 0 { -1.0 } else { 1.0 };
        let (thigh, shin, foot) = (first, first + 1, first + 2);
        let hip = hips_at + hips.apply(rest(thigh) - rest(HIPS));
        let part = s.stride + if k == 0 { 0.0 } else { 0.5 };
        let (ahead, up, tip) = step_of(part, half, duty, lift);
        let tip = tip * going;
        // One foot a little before the other when it stands, more in a crouch.
        let still = (1.0 - going) * side * (-2.5 - 13.0 * crouch - 5.0 * s.aim);
        let out = 10.2 - 3.0 * going + 4.0 * crouch * (1.0 - going) + 2.5 * s.aim * (1.0 - going);
        let ankle = vec3(
            ahead * along_cos + still - 1.5,
            side * out + ahead * along_sin,
            9.0 + up * going.max(0.0) - 0.0,
        );
        let pole = AHEAD * 1.0 + RIGHT * (side * (0.12 + 0.35 * crouch));
        let (upper, lower) = ((rest(shin) - rest(thigh)).length(), (rest(foot) - rest(shin)).length());
        let (knee, ankle) = bend(hip, ankle, upper, lower, pole);
        joints[thigh] = Joint::new(hip, turn_onto((rest(shin) - rest(thigh), AHEAD), (knee - hip, pole)));
        joints[shin] = Joint::new(knee, turn_onto((rest(foot) - rest(shin), AHEAD), (ankle - knee, pole)));
        let splay = side * (0.05 + 0.18 * crouch + 0.1 * s.aim);
        joints[foot] = Joint::new(ankle, Turn3::about_z(splay) * Turn3::about(RIGHT, -tip));
    }

    // The arms, from the chest.
    let shoulder_of = |arm: usize| chest_at + ribs.apply(rest(arm) - rest(CHEST));
    let (up_sin, up_cos) = trig::sin_cos(s.pitch);
    let sight = vec3(up_cos, 0.0, up_sin);
    let over = vec3(-up_sin, 0.0, up_cos);
    let eye = head_at + vec3(6.0, 0.0, 9.0);
    let aim = ease(s.aim);
    // What it holds, raised to the eye.
    let raised = match s.hold {
        Hold::Rifle => eye + sight * 25.0 - over * 17.5 + RIGHT * 7.0,
        _ => eye + sight * 46.0 - over * 9.0 + RIGHT * 3.0,
    };
    // What it holds: where its handle is and the way it points.
    let gun = {
        let (at, way, top) = if s.hold == Hold::Rifle {
            let low = chest_at + ribs.apply(vec3(20.0, 12.0, -12.0));
            let way = unit(mix(ribs.apply(vec3(0.72, -0.5, -0.38)), sight, aim));
            (mix(low, raised, aim), way, mix(vec3(0.3, 0.0, 1.0), over, aim))
        } else {
            (raised, sight, over)
        };
        Joint::new(at, turn_onto((AHEAD, UP), (way, top)))
    };
    let on_gun = |x: f32, y: f32, z: f32| gun.at + gun.turn.apply(vec3(x, y, z));
    let gun_way = |x: f32, y: f32, z: f32| gun.turn.apply(vec3(x, y, z));
    let mut grip = Joint::rest(Vec3::ZERO);
    for (k, first) in ARMS.into_iter().enumerate() {
        let side = if k == 0 { -1.0 } else { 1.0 };
        let (arm, fore, hand) = (first, first + 1, first + 2);
        let shoulder = shoulder_of(arm);
        // Loose at the sides, against the leg of the same side as it goes.
        let (swing, _) = trig::sin_cos(s.stride * tau + if k == 0 { std::f32::consts::PI } else { 0.0 } + 1.2);
        let swing = swing * going * (0.36 + 0.62 * run);
        let (sin, cos) = trig::sin_cos(swing + 0.1 + 0.25 * crouch);
        let fold = 0.22 + 0.2 * going + 1.15 * run + 0.6 * crouch;
        let reach = 53.0 - 12.0 * run - 6.0 * crouch - fold * 2.0;
        let mut to = shoulder + vec3(sin * reach + fold * 9.0, side * (7.0 + 2.0 * run), -cos * reach);
        let mut pole = vec3(-1.0, side * 0.35, -0.15);
        // The way along the hand, and the way its thumb is.
        let mut hand_way = vec3(0.25 + 0.6 * run, side * -0.08, -1.0 + 0.55 * run);
        let mut thumb = vec3(1.0, side * -0.35, 0.3);
        let holds = s.hold != Hold::Nothing;
        let mut curl = 0.25 + 0.75 * run;
        // The right hand round the handle from behind, the left under what is ahead
        // of it or round the right.
        let palm = if k == 1 {
            (on_gun(-7.6, 1.9, 0.6), gun_way(0.93, -0.05, -0.36), gun_way(0.36, 0.1, 0.93))
        } else if s.hold == Hold::Rifle {
            (on_gun(26.0, -6.0, 2.6), gun_way(0.62, 0.78, -0.05), gun_way(0.78, -0.62, 0.1))
        } else {
            (on_gun(-5.5, -5.6, -1.2), gun_way(0.86, 0.42, -0.28), gun_way(0.3, 0.05, 0.95))
        };
        if s.hold == Hold::Rifle {
            (to, hand_way, thumb) = palm;
            pole = mix(vec3(-0.6, side * 0.8, -0.7), vec3(-0.2, side * 0.6, -1.0), aim);
            curl = 1.0;
        } else if holds || s.aim > 0.0 {
            let t = if k == 1 { aim } else { ease(aim * 1.6 - 0.6) };
            to = mix(to, palm.0, t);
            pole = mix(pole, vec3(-0.25, side * 0.75, -1.0), aim);
            hand_way = mix(hand_way, palm.1, t);
            thumb = mix(thumb, palm.2, t);
            curl = if k == 1 && holds { 1.0 } else { curl + (0.95 - curl) * t };
        }
        if s.reach > 0.0 {
            let t = ease(s.reach);
            to = mix(to, chest_at + ribs.apply(vec3(48.0, side * 8.0, 2.0)), t);
            pole = mix(pole, vec3(-0.3, side * 0.7, -1.0), t);
            hand_way = mix(hand_way, vec3(1.0, side * -0.25, 0.1), t);
            thumb = mix(thumb, vec3(0.0, side * -0.4, 1.0), t);
        }
        if s.hands_up > 0.0 {
            let t = ease(s.hands_up);
            to = mix(to, head_at + vec3(7.0, side * 25.0, 14.0), t);
            pole = mix(pole, vec3(0.1, side, -0.8), t);
            hand_way = mix(hand_way, vec3(0.1, side * 0.05, 1.0), t);
            thumb = mix(thumb, vec3(0.1, -side, 0.0), t);
            curl *= 1.0 - t;
        }
        let (upper, lower) = ((rest(fore) - rest(arm)).length(), (rest(hand) - rest(fore)).length());
        let (elbow, wrist) = bend(shoulder, to, upper, lower, pole);
        let back = AHEAD * -1.0;
        joints[arm] = Joint::new(shoulder, turn_onto((rest(fore) - rest(arm), back), (elbow - shoulder, pole)));
        joints[fore] = Joint::new(elbow, turn_onto((rest(hand) - rest(fore), back), (wrist - elbow, pole)));
        let held = REST[hand].end - rest(hand);
        let turn = turn_onto((held, vec3(1.0, 0.0, 0.13)), (hand_way, thumb));
        joints[hand] = Joint::new(wrist, turn);
        // The fingers bend about the way across the palm.
        let across = vec3(0.99, 0.0, 0.13);
        let first = FINGERS[k];
        let knuckles = turn * Turn3::about(across, side * -1.15 * curl);
        let at = wrist + turn.apply(rest(first) - rest(hand));
        joints[first] = Joint::new(at, knuckles);
        let tips = knuckles * Turn3::about(across, side * -1.25 * curl);
        joints[first + 1] = Joint::new(at + knuckles.apply(rest(first + 1) - rest(first)), tips);
        if k == 1 {
            // It goes where the hand does.
            let from = |v: Vec3| turn_onto((palm.1, palm.2), (hand_way, thumb)).apply(v);
            let turned = turn_onto((palm.1, palm.2), (hand_way, thumb)) * gun.turn;
            grip = Joint::new(wrist + from(gun.at - palm.0), turned);
        }
    }

    let mut out = Pose { joints, grip };
    if s.fall > 0.0 {
        fall(&mut out, s);
    }
    // The way it faces, and units.
    let facing = Turn3::about_z(s.heading);
    for joint in out.joints.iter_mut().chain([&mut out.grip]) {
        joint.at = facing.apply(joint.at) * CM;
        joint.turn = facing * joint.turn;
    }
    out
}

/// Lets a pose go to the ground: the knees give, then the trunk goes over, and the
/// limbs come to rest where they fall.
fn fall(out: &mut Pose, s: &Stance) {
    let t = s.fall.clamp(0.0, 1.0);
    let over = ease(t * 1.25 - 0.25);
    let sink = ease(t * 1.3 - 0.3);
    let onto = s.onto;
    // The trunk, tipping about the hips.
    let tip = Turn3::about(RIGHT, onto * 1.5 * over);
    let hips = vec3(onto * -14.0 * over, 0.0, 96.0 + (13.5 - 96.0) * (0.5 * sink + 0.5 * over));
    let place = |bone: usize| REST[bone].at - REST[HIPS].at;
    let lay = |bone: usize| hips + tip.apply(place(bone));
    let from = out.joints.clone();
    let blend = |a: Turn3, b: Turn3, t: f32| {
        // Along the shorter way from one to the other.
        let t = f64::from(t);
        let same = a.x * b.x + a.y * b.y + a.z * b.z + a.w * b.w;
        let k = if same < 0.0 { -t } else { t };
        let q = |a: f64, b: f64| a * (1.0 - t) + b * k;
        Turn3::new(q(a.x, b.x), q(a.y, b.y), q(a.z, b.z), q(a.w, b.w)).unit().unwrap_or(b)
    };
    for bone in [HIPS, SPINE, CHEST, NECK, HEAD] {
        let roll = if bone == HEAD { Turn3::about(UP, 0.9 * over) * Turn3::about(RIGHT, -0.25 * onto * over) } else { Turn3::NONE };
        out.joints[bone] = Joint::new(mix(from[bone].at, lay(bone), sink), blend(from[bone].turn, tip * roll, sink));
    }
    // The limbs lie flat, some out and some bent.
    let limb = |out: &mut Pose, bones: [usize; 3], ways: [Vec3; 2], pole: Vec3, own: Vec3| {
        let start = lay(bones[0]);
        let long = |k: usize| (REST[bones[k + 1]].at - REST[bones[k]].at).length();
        let flat = |mut p: Vec3, least: f32| {
            p.z = p.z.max(least + (1.0 - over) * 20.0);
            p
        };
        let middle = flat(start + unit(ways[0]) * long(0), 6.5);
        let end = flat(middle + unit(ways[1]) * long(1), 5.0);
        let rest_way = |k: usize| REST[bones[k + 1]].at - REST[bones[k]].at;
        let turns = [
            turn_onto((rest_way(0), own), (middle - start, pole)),
            turn_onto((rest_way(1), own), (end - middle, pole)),
        ];
        for (k, (at, turn)) in [(start, turns[0]), (middle, turns[1]), (end, turns[1])].into_iter().enumerate() {
            let was = from[bones[k]];
            out.joints[bones[k]] = Joint::new(mix(was.at, at, sink), blend(was.turn, turn, sink));
        }
    };
    let down = |v: Vec3| vec3(v.x * onto, v.y, v.z);
    let floor = vec3(0.0, 0.0, -0.18);
    let front = vec3(0.0, 0.0, -onto);
    limb(out, [ARMS[0], ARMS[0] + 1, ARMS[0] + 2],
        [down(vec3(0.45, -0.9, 0.0)) + floor, down(vec3(1.0, -0.1, 0.0)) + floor], front * -1.0, AHEAD * -1.0);
    limb(out, [ARMS[1], ARMS[1] + 1, ARMS[1] + 2],
        [down(vec3(-0.5, 0.75, 0.0)) + floor, down(vec3(-0.8, 0.5, 0.0)) + floor], front * -1.0, AHEAD * -1.0);
    limb(out, [LEGS[0], LEGS[0] + 1, LEGS[0] + 2],
        [down(vec3(-1.0, -0.22, 0.0)) + floor, down(vec3(-1.0, -0.05, 0.0)) + floor], front, AHEAD);
    limb(out, [LEGS[1], LEGS[1] + 1, LEGS[1] + 2],
        [down(vec3(-0.75, 0.62, 0.0)) + floor, down(vec3(-0.95, -0.42, 0.0)) + floor], front, AHEAD);
    for (k, arm) in ARMS.into_iter().enumerate() {
        let hand = out.joints[arm + 2];
        for finger in [FINGERS[k], FINGERS[k] + 1] {
            let at = hand.at + hand.turn.apply(REST[finger].at - REST[arm + 2].at);
            out.joints[finger] = Joint::new(at, hand.turn);
        }
    }
    let hand = out.joints[ARMS[1] + 2];
    out.grip = Joint::new(hand.at, hand.turn);
}
