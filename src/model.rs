/// Représente les différentes plages de vitesse du projet.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpeedRange {
    Stopped,
    Slow,
    Medium,
    Fast,
    Max,
}

/// Type d'objet dans le décor.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DecorKind {
    Bush,
    Rock,
    Tree,
    Cactus,
    Building,
}

/// Représente un objet du décor généré.
#[derive(Debug, Clone)]
pub struct DecorObject {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    pub kind: DecorKind,
    pub variant: u32,
    pub age: f32,
}

/// Représente l'état global de l'application.
#[derive(Debug, Clone)]
pub struct AppState {
    pub speed: f32,
    pub max_speed: f32,
    pub acceleration_step: f32,
    pub natural_brake: f32,

    pub road_offset: f32,
    pub wheel_rotation: f32,

    pub decor_objects: Vec<DecorObject>,
    pub decor_spawn_timer: f32,
    pub decor_counter: u32,
}

impl AppState {
    /// Crée l'état initial du programme.
    pub fn new() -> Self {
        Self {
            speed: 0.0,
            max_speed: 80.0,

            // on ralentit la montée pour mieux profiter du décor
            acceleration_step: 4.5,
            natural_brake: 1.8,

            road_offset: 0.0,
            wheel_rotation: 0.0,

            decor_objects: Vec::new(),
            decor_spawn_timer: 0.0,
            decor_counter: 0,
        }
    }

    /// Augmente la vitesse sans dépasser la vitesse maximale.
    pub fn accelerate(&mut self, delta: f32) {
        self.speed += self.acceleration_step * delta;
        if self.speed > self.max_speed {
            self.speed = self.max_speed;
        }
    }

    /// Diminue la vitesse sans passer sous zéro.
    pub fn brake(&mut self, delta: f32) {
        self.speed -= self.acceleration_step * delta;
        if self.speed < 0.0 {
            self.speed = 0.0;
        }
    }

    /// Fait ralentir naturellement la moto quand on n'accélère pas.
    pub fn apply_natural_brake(&mut self, delta: f32) {
        self.speed -= self.natural_brake * delta;
        if self.speed < 0.0 {
            self.speed = 0.0;
        }
    }

    /// Met à jour les variables visuelles liées au mouvement.
    pub fn update_motion(&mut self, delta: f32) {
        self.road_offset += self.speed * 3.0 * delta;
        self.wheel_rotation += self.speed * 0.15 * delta;
    }

    /// Retourne la plage de vitesse actuelle.
    pub fn speed_range(&self) -> SpeedRange {
        if self.speed == 0.0 {
            SpeedRange::Stopped
        } else if self.speed <= 18.0 {
            SpeedRange::Slow
        } else if self.speed <= 36.0 {
            SpeedRange::Medium
        } else if self.speed <= 65.0 {
            SpeedRange::Fast
        } else {
            SpeedRange::Max
        }
    }
    
}
