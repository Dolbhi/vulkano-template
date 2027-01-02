use std::ops::{Deref, DerefMut};

use crate::{
    input::InputState,
    physics::ColliderSystem,
    // LOGIC_PROFILER,
};

use super::{transform::TransformSystem, Camera};

use legion::{systems::{ParallelRunnable, ResourceSet}, *};

/// stores game data and handles logic updates
///
/// SAFETY:
/// - Mutex<GameWorld> serializes all access.
/// - Every inserted resource is Send + Sync (enforced by GameResources).
/// - schedule is built only with add_system(), whose systems are
///   ParallelRunnable (Send + Sync). Never use add_thread_local*.
pub struct GameWorld {
    pub world: World,
    pub resources: GameResources,
}

#[derive(Default)]
pub struct GameResources {
    inner: Resources, // pub transforms: TransformSystem,
                      // pub colliders: ColliderSystem,
                      // pub camera: Camera,
                      // pub last_delta_time: f32,
                      // pub fixed_seconds: f32,
                      // pub inputs: InputState,
}
/// Wrapper for game time and last delta time, both in seconds
pub struct GameTime(pub f32, pub f32);

impl GameWorld {
    pub fn new() -> Self {
        let mut transforms = TransformSystem::new();
        let colliders = ColliderSystem::new();
        let mut world = World::default();
        let camera = Camera::from_transform(transforms.next().unwrap());
        world.push((camera.transform,));

        // colliders.
        let mut resources = GameResources::default();
        resources.insert(transforms);
        resources.insert(colliders);
        resources.insert(camera);
        resources.insert(GameTime(0.0, 0.0));
        resources.insert(InputState::default());

        Self { world, resources }
    }

    /// call before execute_schedule
    pub fn update_time(&mut self, delta_time: f32) {
        if let Some(mut game_time) = self.resources.get_mut::<GameTime>() {
            game_time.0 = delta_time;
            game_time.1 += delta_time;
        }
    }

    /// see `update_time`
    pub fn execute_schedule(&mut self, schedule: &mut Schedule) {
        self.resources.execute_schedule(&mut self.world, schedule);
    }
    pub fn run_system(&mut self, system: impl ParallelRunnable + 'static) {
        self.resources.run_system(&mut self.world, system);
    }

    /// clear the world and transforms and reset the camera
    pub fn clear(&mut self) {
        *self = Self::new();
        // self.world.clear();
        // self.transforms = TransformSystem::new();
        // self.camera = Camera::from_transform(self.transforms.next().unwrap());
        // self.world.push((self.camera.transform,));
    }
}
impl Default for GameWorld {
    fn default() -> Self {
        Self::new()
    }
}

// SAFETY: only Send + Sync resources may be inserted, and all access is
// serialized by the Mutex around GameWorld.
unsafe impl Send for GameResources {}

impl GameResources {
    pub fn insert<T: Send + Sync + 'static>(&mut self, value: T) {
        self.inner.insert(value);
    }
    pub fn remove<T: Send + Sync + 'static>(&mut self) -> Option<T> {
        self.inner.remove()
    }
    pub fn get_mut<T: Send + Sync + 'static>(
        &mut self,
    ) -> Option<impl DerefMut<Target = T> + use<'_, T>> {
        self.inner.get_mut::<T>()
    }
    pub fn get<T: Send + Sync + 'static>(&self) -> Option<impl Deref<Target = T> + use<'_, T>> {
        self.inner.get()
    }
    pub fn fetch_mut<'a, T: ResourceSet<'a>>(&'a mut self) -> T::Result {
        T::fetch_mut(&mut self.inner)
    }
    // pub fn fetch<'a, T: ResourceSet<'a>>(&'a self) -> T::Result {
    //     <&T>::fetch(&self.inner)
    // }

    pub fn transforms(&mut self) -> impl DerefMut<Target = TransformSystem> + use<'_> {
        self.get_mut().unwrap()
    }
    pub fn colliders(&mut self) -> impl DerefMut<Target = ColliderSystem> + use<'_> {
        self.get_mut().unwrap()
    }

    fn execute_schedule(&mut self, world: &mut World, schedule: &mut Schedule) {
        schedule.execute(world, &mut self.inner);
    }
    fn run_system(&mut self, world: &mut World, mut system: impl ParallelRunnable + 'static) {
        system.run(world, &mut self.inner);
    }
}
