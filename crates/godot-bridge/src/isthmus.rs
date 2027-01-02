//! A walk over the whole Isthmus. Everything is measured from a point near the player, in metres with north
//! towards +z and east towards -x, because far from it the numbers of the engine are too coarse.

use std::collections::{HashMap, HashSet, VecDeque};
use std::sync::mpsc::{Receiver, Sender, TryRecvError, channel};
use std::sync::{Arc, Condvar, Mutex};
use std::thread::JoinHandle;

use godot::prelude::*;
use simulation::{
    Airfield, Extent, Far, Inks, Isthmus, Kind, Paint, Piece, Place, Point, REGIONS, Railways,
    Sheet, Strongpoint, Walk,
};

use crate::land::{facing, rectangle};
use crate::map::place;
use crate::{count, own_number, rows, side_name};

/// The point that everything is measured from is always a multiple of this many metres, so that the pattern
/// of the snow goes on where it was. It moves once the player is so far from it.
const POINTS_APART: i32 = 5_000;
const MOVES_BEYOND: f64 = 3_500.0;
/// Threads that prepare the ground, besides the game's own.
const WORKERS: usize = 3;

/// Which wish this is. Workers can finish a newer one first.
type Wish = u64;

/// What the workers have to do. The nearest piece comes first, and a newer wish replaces the older one.
#[derive(Default)]
struct Wishes {
    way: Option<(Wish, Point, Point)>,
    /// By the number of the map that asks.
    maps: Vec<(Wish, i32, Sheet, Inks)>,
    pieces: Vec<Place>,
    colors: [Paint; 8],
    /// The ground far away.
    far: Vec<Place>,
    far_colors: [Paint; 5],
    is_over: bool,
}

enum Job {
    Way(Wish, Point, Point),
    Map(Wish, i32, Sheet, Inks),
    Piece(Place, [Paint; 8]),
    Far(Place, [Paint; 5]),
}

enum Done {
    Way(Wish, Vec<Point>),
    Map(Wish, i32, Sheet, Vec<u8>),
    Piece(Piece),
    Far(Far),
}

impl Wishes {
    fn next(&mut self) -> Option<Job> {
        if let Some((wish, from, to)) = self.way.take() {
            return Some(Job::Way(wish, from, to));
        }
        if let Some(piece) = self.pieces.pop() {
            return Some(Job::Piece(piece, self.colors));
        }
        if let Some(far) = self.far.pop() {
            return Some(Job::Far(far, self.far_colors));
        }
        let (wish, map, sheet, inks) = self.maps.pop()?;
        Some(Job::Map(wish, map, sheet, inks))
    }
}

/// Threads that work out the ground while the game goes on.
struct Workers {
    wishes: Arc<(Mutex<Wishes>, Condvar)>,
    done: Receiver<Done>,
    threads: Vec<JoinHandle<()>>,
}

impl Workers {
    fn new() -> Self {
        let wishes = Arc::new((Mutex::new(Wishes::default()), Condvar::new()));
        let (sends, done) = channel();
        let threads = (0..WORKERS)
            .map(|_| {
                let (wishes, sends) = (Arc::clone(&wishes), sends.clone());
                std::thread::spawn(move || works(&wishes, &sends))
            })
            .collect();
        Self {
            wishes,
            done,
            threads,
        }
    }

    fn wish(&self, change: impl FnOnce(&mut Wishes)) {
        let (wishes, comes) = &*self.wishes;
        change(&mut wishes.lock().expect("no worker has failed"));
        comes.notify_all();
    }
}

impl Drop for Workers {
    fn drop(&mut self) {
        self.wish(|wishes| wishes.is_over = true);
        for thread in self.threads.drain(..) {
            thread.join().expect("no worker has failed");
        }
    }
}

fn works(wishes: &(Mutex<Wishes>, Condvar), sends: &Sender<Done>) {
    let isthmus = Isthmus::get();
    let (wishes, comes) = wishes;
    loop {
        let job = {
            let mut wishes = wishes.lock().expect("no worker has failed");
            loop {
                if wishes.is_over {
                    return;
                }
                if let Some(job) = wishes.next() {
                    break job;
                }
                wishes = comes.wait(wishes).expect("no worker has failed");
            }
        };
        let done = match job {
            Job::Way(wish, from, to) => Done::Way(wish, isthmus.way(from, to)),
            Job::Map(wish, map, sheet, inks) => {
                let picture = isthmus.map(sheet, &inks);
                Done::Map(wish, map, sheet, picture)
            }
            Job::Piece(corner, colors) => Done::Piece(Piece::new(corner, &colors)),
            Job::Far(corner, colors) => Done::Far(Far::new(corner, &colors)),
        };
        if sends.send(done).is_err() {
            return;
        }
    }
}

/// Asks for these squares, the nearest first, instead of those that nobody works on yet.
fn asks_for(
    corners: &PackedVector2Array,
    wished: &mut Vec<Place>,
    awaited: &mut HashSet<(i32, i32)>,
) {
    let key = |at: &Place| (at.east, at.north);
    for square in wished.drain(..) {
        awaited.remove(&key(&square));
    }
    let corners = corners.as_slice().iter().rev();
    let wanted = corners.map(|at| Place::from(point(*at)));
    wished.extend(wanted.filter(|at| !awaited.contains(&key(at))));
    awaited.extend(wished.iter().map(key));
}

/// A square of ground for a mesh, measured from its south-western corner. Its heights are so many metres
/// apart.
fn ground(
    corner: Place,
    heights: &[f32],
    slopes: &[[f32; 2]],
    apart: i32,
    picture: Vec<u8>,
) -> VarDictionary {
    let points = heights.len().isqrt();
    let vertices = heights.iter().enumerate().map(|(index, height)| {
        let metres = |point: usize| (count(point) * apart) as f32;
        Vector3::new(-metres(index % points), *height, metres(index / points))
    });
    let slopes = slopes.iter();
    let normals = slopes.map(|[east, north]| Vector3::new(*east, 1.0, -north).normalized());
    let mut made = VarDictionary::new();
    made.set("corner", Vector2i::new(corner.east, corner.north));
    made.set("vertices", &vertices.collect::<PackedVector3Array>());
    made.set("normals", &normals.collect::<PackedVector3Array>());
    made.set("picture", &PackedByteArray::from(picture));
    made
}

/// Someone who walks over the Isthmus, and the ground around them.
#[derive(GodotClass)]
#[class(no_init, base = RefCounted)]
struct IsthmusWalk {
    walk: Walk,
    /// Everything is measured from here.
    from: Place,
    workers: Workers,
    /// Pieces that were asked for and haven't come yet.
    awaited: HashSet<(i32, i32)>,
    pieces: VecDeque<Piece>,
    /// The same for the ground far away.
    awaited_far: HashSet<(i32, i32)>,
    far: VecDeque<Far>,
    /// The newest picture of each map that hasn't been taken yet.
    maps: HashMap<i32, (Sheet, Vec<u8>)>,
    /// How many wishes there were for ways and maps.
    wishes: Wish,
    /// The wish that each map's newest picture came from.
    newest: HashMap<i32, Wish>,
    /// The way to where the player wants to go, while it is still being looked for.
    awaited_way: Option<Wish>,
}

fn paint(color: Color) -> Paint {
    [color.r, color.g, color.b]
}

fn paints<const COUNT: usize>(colors: &PackedColorArray) -> [Paint; COUNT] {
    std::array::from_fn(|index| paint(colors[index]))
}

/// A place on the map, in metres.
fn on_the_map(at: Point) -> Vector2 {
    Vector2::new(at.east, at.north)
}

fn point(at: Vector2) -> Point {
    Point {
        east: at.x,
        north: at.y,
    }
}

fn nearest_corner(metres: f64) -> i32 {
    (metres / f64::from(POINTS_APART)).round() as i32 * POINTS_APART
}

impl IsthmusWalk {
    /// Where a point on the map is drawn, on the ground.
    fn drawn(&self, at: Point) -> Vector3 {
        let height = Isthmus::get().drawn_height(at.east.into(), at.north.into());
        let from = Point::from(self.from);
        Vector3::new(from.east - at.east, height, at.north - from.north)
    }

    fn takes_what_is_done(&mut self) {
        loop {
            match self.workers.done.try_recv() {
                Ok(Done::Way(wish, way)) => {
                    // A click after it asks for another one.
                    if self.awaited_way == Some(wish) {
                        self.walk.sets_out(way);
                        self.awaited_way = None;
                    }
                }
                Ok(Done::Map(wish, map, sheet, picture)) => {
                    let newest = self.newest.entry(map).or_default();
                    if wish > *newest {
                        *newest = wish;
                        self.maps.insert(map, (sheet, picture));
                    }
                }
                Ok(Done::Piece(piece)) => self.pieces.push_back(piece),
                Ok(Done::Far(far)) => self.far.push_back(far),
                Err(TryRecvError::Empty) => return,
                Err(TryRecvError::Disconnected) => panic!("a worker has failed"),
            }
        }
    }
}

#[godot_api]
impl IsthmusWalk {
    /// Starts at a place on the map.
    #[func]
    fn start(at: Vector2) -> Gd<Self> {
        let at = point(at);
        Gd::from_object(Self {
            walk: Walk::from(at),
            from: Place {
                east: nearest_corner(at.east.into()),
                north: nearest_corner(at.north.into()),
            },
            workers: Workers::new(),
            awaited: HashSet::new(),
            pieces: VecDeque::new(),
            awaited_far: HashSet::new(),
            far: VecDeque::new(),
            maps: HashMap::new(),
            wishes: 0,
            newest: HashMap::new(),
            awaited_way: None,
        })
    }

    /// Whoever looks at the ground is at this place on the map now.
    #[func]
    fn stand_at(&mut self, at: Vector2) {
        self.awaited_way = None;
        self.walk = Walk::from(point(at));
    }

    /// The rectangle around all the grounds of the war, in metres.
    #[func]
    fn bounds() -> Rect2 {
        let all = REGIONS.into_iter().map(rectangle);
        all.reduce(|one, other| one.merge(other))
            .expect("there is a region")
    }

    /// The rectangle of the ground that this place is on, or that is closest to it.
    #[func]
    fn region_around(at: Vector2) -> Rect2 {
        rectangle(Extent::around(point(at)))
    }

    /// The place on a ground that is closest to this one.
    #[func]
    fn inside(at: Vector2) -> Vector2 {
        on_the_map(Isthmus::inside(point(at)))
    }

    /// The side of a piece of ground, in metres.
    #[func]
    fn side() -> i32 {
        Piece::SIDE
    }

    /// Where the player is on the map.
    #[func]
    fn place(&self) -> Vector2 {
        on_the_map(self.walk.at())
    }

    /// Where the player is drawn, on the ground.
    #[func]
    fn at(&self) -> Vector3 {
        let [east, north] = self.walk.east_and_north();
        Vector3::new(
            (f64::from(self.from.east) - east) as f32,
            Isthmus::get().drawn_height(east, north),
            (north - f64::from(self.from.north)) as f32,
        )
    }

    /// The point on the map that everything is measured from now.
    #[func]
    fn measured_from(&self) -> Vector2i {
        Vector2i::new(self.from.east, self.from.north)
    }

    /// Measures from somewhere closer once the player is far from it, and says how far everything that is
    /// drawn has to move.
    #[func]
    fn come_closer(&mut self) -> Vector3 {
        let [east, north] = self.walk.east_and_north();
        let was = self.from;
        for (from, at) in [(&mut self.from.east, east), (&mut self.from.north, north)] {
            if (at - f64::from(*from)).abs() > MOVES_BEYOND {
                *from = nearest_corner(at);
            }
        }
        Vector3::new(
            (self.from.east - was.east) as f32,
            0.0,
            (was.north - self.from.north) as f32,
        )
    }

    /// Goes this way on the screen for so many seconds.
    #[func]
    fn go(&mut self, way: Vector2, seconds: f32) {
        self.awaited_way = None;
        self.walk.goes((-way.x).atan2(way.y), seconds);
    }

    /// Looks for the fastest way to a place on the map, and follows it once it is found.
    #[func]
    fn march(&mut self, to: Vector2) {
        self.walk.halts();
        self.wishes += 1;
        self.awaited_way = Some(self.wishes);
        let way = (self.wishes, self.walk.at(), point(to));
        self.workers.wish(|wishes| wishes.way = Some(way));
    }

    #[func]
    fn halt(&mut self) {
        self.awaited_way = None;
        self.walk.halts();
    }

    /// Follows the way for so many seconds.
    #[func]
    fn follow(&mut self, seconds: f32) {
        self.takes_what_is_done();
        self.walk.marches(seconds);
    }

    #[func]
    fn is_marching(&self) -> bool {
        self.awaited_way.is_some() || !self.walk.way().is_empty()
    }

    /// The way ahead on the map, from the next point on.
    #[func]
    fn way(&self) -> PackedVector2Array {
        let way = self.walk.way().iter().rev();
        way.map(|at| on_the_map(*at)).collect()
    }

    /// How high the ground is drawn at this place on the map.
    #[func]
    fn height(at: Vector2) -> f32 {
        Isthmus::get().drawn_height(at.x.into(), at.y.into())
    }

    /// Asks for these pieces of ground, by their south-western corners, the nearest first. Those that were
    /// asked for before and aren't among them don't come any more.
    #[func]
    fn ask_for(&mut self, corners: PackedVector2Array, colors: PackedColorArray) {
        self.takes_what_is_done();
        let awaited = &mut self.awaited;
        self.workers.wish(|wishes| {
            asks_for(&corners, &mut wishes.pieces, awaited);
            wishes.colors = paints(&colors);
        });
    }

    /// The same for the ground far away.
    #[func]
    fn ask_for_far(&mut self, corners: PackedVector2Array, colors: PackedColorArray) {
        self.takes_what_is_done();
        let awaited = &mut self.awaited_far;
        self.workers.wish(|wishes| {
            asks_for(&corners, &mut wishes.far, awaited);
            wishes.far_colors = paints(&colors);
        });
    }

    /// The next square of the ground far away that is ready, or nothing.
    #[func]
    fn next_far(&mut self) -> VarDictionary {
        self.takes_what_is_done();
        let Some(far) = self.far.pop_front() else {
            return VarDictionary::new();
        };
        self.awaited_far
            .remove(&(far.corner.east, far.corner.north));
        ground(
            far.corner,
            &far.heights,
            &far.slopes,
            Far::APART,
            far.picture,
        )
    }

    /// The side of a square of the ground far away, in metres, how far apart its heights are, and how many
    /// pixels its picture has on each side.
    #[func]
    fn far_side() -> i32 {
        Far::SIDE
    }

    #[func]
    fn far_apart() -> i32 {
        Far::APART
    }

    #[func]
    fn far_pixels() -> i32 {
        Far::PIXELS
    }

    /// The next piece of ground that is ready, or nothing. Its places are measured from its own
    /// south-western corner, and the trees are buffers of MultiMeshes for meshes one metre tall.
    #[func]
    fn next_piece(&mut self) -> VarDictionary {
        self.takes_what_is_done();
        let Some(piece) = self.pieces.pop_front() else {
            return VarDictionary::new();
        };
        self.awaited
            .remove(&(piece.corner.east, piece.corner.north));
        let trees = |pines: bool| -> PackedFloat32Array {
            let trees = piece.trees.iter().filter(|[east, north, ..]| {
                let its_own = own_number(
                    north + piece.corner.north as f32,
                    -east - piece.corner.east as f32,
                );
                (its_own < ONE_PINE_IN) == pines
            });
            let numbers = trees.flat_map(|[east, north, ground, tall]| {
                let turned = own_number(-east, *north) * std::f32::consts::TAU;
                let basis = Basis::from_axis_angle(Vector3::UP, turned)
                    * Basis::from_scale(Vector3::splat(*tall));
                let at = Transform3D::new(basis, Vector3::new(-east, *ground, *north));
                rows(at).into_iter().flatten()
            });
            numbers.collect()
        };
        let (spruces, pines) = (trees(false), trees(true));
        let mut made = ground(
            piece.corner,
            &piece.heights,
            &piece.slopes,
            Piece::APART,
            piece.picture,
        );
        made.set("spruces", &spruces);
        made.set("pines", &pines);
        made
    }

    /// Where the houses in a square of the map are drawn.
    #[func]
    fn houses(&self, corner: Vector2i, side: i32) -> PackedVector3Array {
        let houses = Isthmus::get().houses(place(corner), side).into_iter();
        houses.map(|house| self.drawn(house)).collect()
    }

    /// One transform for each bunker in a square of the map.
    #[func]
    fn bunkers(&self, corner: Vector2i, side: i32) -> Array<Transform3D> {
        let bunkers = Isthmus::get().bunkers(place(corner), side).into_iter();
        bunkers
            .map(|bunker| Transform3D::new(facing(bunker.faces), self.drawn(bunker.at)))
            .collect()
    }

    /// Every trench, from corner to corner on the map.
    #[func]
    fn trenches() -> Array<PackedVector2Array> {
        let trenches = Isthmus::get().trenches().iter();
        trenches
            .map(|line| {
                line.iter()
                    .map(|at| on_the_map(*at))
                    .collect::<PackedVector2Array>()
            })
            .collect()
    }

    /// The middle of the field in front of each platoon's part of the trenches, on the map.
    #[func]
    fn fields() -> PackedVector2Array {
        fields().map(|(field, _)| on_the_map(field)).collect()
    }

    /// Which way each of them faces, as a turn of what looks along -z.
    #[func]
    fn field_turns() -> Array<Basis> {
        fields().map(|(_, part)| facing(part.faces)).collect()
    }

    /// How long each of those parts is.
    #[func]
    fn field_widths() -> PackedFloat32Array {
        fields().map(|(_, part)| part.width).collect()
    }

    /// Asks for a picture of the map, from this south-western corner on. `waters` has a color for the lakes,
    /// the rivers with a current, the sea and the Arctic Ocean. A newer wish of the same map replaces the
    /// older one.
    #[func]
    fn ask_for_a_map(
        &mut self,
        map: i32,
        from: Vector2,
        metres: f32,
        size: Vector2i,
        inks: PackedColorArray,
        waters: PackedColorArray,
    ) {
        let [
            woods,
            open,
            swamp,
            village,
            nothing,
            road,
            paved_road,
            dark,
            light,
            river,
            trench,
            border,
        ] = paints(&inks);
        let sheet = Sheet {
            from: point(from),
            metres,
            width: size.x as usize,
            height: size.y as usize,
        };
        let inks = Inks {
            covers: [woods, open, swamp],
            village,
            waters: paints(&waters),
            nothing,
            road,
            paved_road,
            dark,
            light,
            river,
            trench,
            border,
        };
        self.wishes += 1;
        let wish = self.wishes;
        self.workers.wish(|wishes| {
            wishes.maps.retain(|asked| asked.1 != map);
            wishes.maps.push((wish, map, sheet, inks));
        });
    }

    /// The picture that this map asked for, or nothing if it isn't there yet.
    #[func]
    fn next_map(&mut self, map: i32) -> VarDictionary {
        self.takes_what_is_done();
        let mut made = VarDictionary::new();
        if let Some((sheet, picture)) = self.maps.remove(&map) {
            made.set("from", on_the_map(sheet.from));
            made.set("metres", sheet.metres);
            made.set(
                "size",
                Vector2i::new(count(sheet.width), count(sheet.height)),
            );
            made.set("picture", &PackedByteArray::from(picture));
        }
        made
    }

    /// The places with a name: what they are called, where they are on the map, how important they are from
    /// 0 to 2, and what they are.
    #[func]
    fn names() -> Array<VarDictionary> {
        let names = Isthmus::get().names().iter().map(|name| {
            let mut made = VarDictionary::new();
            made.set("name", &GString::from(name.name.as_str()));
            made.set("at", on_the_map(name.at.into()));
            made.set("size", i32::from(name.size));
            let kind = match name.kind {
                Kind::Place => "place",
                Kind::Water => "water",
                Kind::Swamp => "swamp",
            };
            made.set("kind", kind);
            made
        });
        names.collect()
    }

    /// The railway stations on the map and the airfields: what they are called, where they are and their `kind`,
    /// which is `station` or `airfield`. An airfield has a `side` as well.
    #[func]
    fn landmarks() -> Array<VarDictionary> {
        let on_it = |at: &Point| Isthmus::inside(*at).distance(*at) < 1.0;
        let stations = Railways::stations().filter(|(_, at)| on_it(at));
        let stations = stations.map(|(name, at)| {
            vdict! { "name" => name, "at" => on_the_map(at), "kind" => "station" }
        });
        let airfields = Airfield::on_the_map().filter(|(_, at, _)| on_it(&Point::from(*at)));
        let airfields = airfields.map(|(name, at, side)| {
            vdict! {
                "name" => name,
                "at" => on_the_map(at.into()),
                "kind" => "airfield",
                "side" => side_name(side),
            }
        });
        stations.chain(airfields).collect()
    }
}

/// One tree in so many is a pine, as in Summa.
const ONE_PINE_IN: f32 = 0.3;

fn fields() -> impl Iterator<Item = (Point, Strongpoint)> {
    let parts = Isthmus::get().strongpoints();
    parts.iter().map(|part| (Isthmus::field(part), *part))
}
