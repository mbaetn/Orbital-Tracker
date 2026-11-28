use sgp4::{Constants, Elements, MinutesSinceEpoch, Prediction};
use std::error::Error;
use super::api::TleData;
use chrono::{DateTime, Utc};

/// SGP4 Propagator, derives positions and velocities for a given satellite using [TleData] structure
pub struct SGP4Propagator {
    constants: Constants,
    epoch: DateTime<Utc>,
}
impl SGP4Propagator {

    /// Initializes propagator
    /// # Argument
    /// `target` : satellite informations obtained with an API call
    pub fn new(target: &TleData) -> Result<Self, Box<dyn Error>> {
        let elt = Elements::from_tle(
            Some("ISS".to_string()),
            // Some(target.name.to_owned()),
            target.line_1.as_bytes(),
            target.line_2.as_bytes()
        )?;
        let epoch = elt.datetime;
        let epoch_utc = epoch.and_utc();

        let constants = Constants::from_elements(&elt)?;

        Ok(SGP4Propagator { constants, epoch:epoch_utc})
    }

    /// Calculate the SGP4 position and velocity current predictions
    pub fn get_position(&self, time:DateTime<Utc>)-> Result<Prediction,sgp4::Error>{
        let delta = time.signed_duration_since(self.epoch);
        let minute_since_epoch = delta.num_milliseconds() as f64 / 60_000.0; // Take milliseconds to keep decimal precision
        self.constants.propagate(MinutesSinceEpoch(minute_since_epoch))
    }

    /// Derives the footprint of a satellite
    pub fn get_footprint(position: [f64;3])-> f64{
        let earth_radius = 6371.0; // In km because position in km
        let r = (position[0].powi(2) + position[1].powi(2) + position[2].powi(2)).sqrt();
        let h = (r - earth_radius).max(0.0);
        let min_elevation_deg :f64 = 10.0;
        let el = min_elevation_deg.to_radians();

        // Geocentrical angle (rad)
        let cos_arg = ((earth_radius / (earth_radius+h)) * el.cos()).clamp(-1.0, 1.0);
        cos_arg.acos() - el
    }

}