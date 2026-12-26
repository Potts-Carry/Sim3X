//! Tells programs on this computer of X-Plane's air at the points they ask for.
//!
//! X-Plane answers a plugin alone, on its own thread, and says that it is not for every frame.
//! So there is one point in a frame at most and ten in a second, fewer if X-Plane takes long for
//! one, and the log says how long it took. An X-Plane before version 12 cannot be asked: the
//! function is looked for by its name, so that the plugin works there too, without this.

#![allow(unsafe_code, reason = "X-Plane's SDK is a C library")]

use std::ffi::{CStr, c_char, c_int, c_void};
use std::ptr::NonNull;
use std::time::{Duration, Instant};

use sim_air_link::{Air, CLOUDS, Cloud, DEFAULT_PORT, Point, Teller, WINDS, Wind};
use sim3x_cockpit::Tally;

use crate::sim::Sim;

/// Environment variable with another port for the questions.
const PORT_ENV: &str = "SIM3X_AIR_PORT";
const FUNCTION: &CStr = c"XPLMGetWeatherAtLocation";
/// X-Plane is left alone for so many times as long as it took for the last point. All of this
/// then takes no more than a hundredth of its time.
const REST: u32 = 100;

/// `XPLMGetWeatherAtLocation_f`: latitude, longitude, height above the sea in metres, and room
/// for what is there.
type GetWeather = unsafe extern "C" fn(f64, f64, f64, *mut WeatherInfo) -> c_int;

#[link(name = "XPLM_64", kind = "raw-dylib")]
unsafe extern "C" {
    fn XPLMFindSymbol(name: *const c_char) -> *mut c_void;
}

/// `XPLMWeatherInfoWinds_t`: metres, metres a second and true degrees.
#[allow(dead_code, reason = "it has all that X-Plane writes")]
#[derive(Debug, Clone, Copy, Default)]
#[repr(C)]
struct WindLayer {
    altitude: f32,
    speed: f32,
    direction: f32,
    gust_speed: f32,
    shear: f32,
    turbulence: f32,
}

/// `XPLMWeatherInfoClouds_t`: metres above the sea, and a cover from zero to one.
#[derive(Debug, Clone, Copy, Default)]
#[repr(C)]
struct CloudLayer {
    kind: f32,
    coverage: f32,
    top: f32,
    base: f32,
}

/// `XPLMWeatherInfo_t` as X-Plane 12.0 has it. Later ones add more behind it, and only for whom
/// asks for a larger one.
#[allow(dead_code, reason = "as above")]
#[derive(Debug, Clone, Copy, Default)]
#[repr(C)]
struct WeatherInfo {
    struct_size: c_int,
    temperature: f32,
    dewpoint: f32,
    pressure: f32,
    precipitation: f32,
    wind_direction: f32,
    wind_speed: f32,
    turbulence: f32,
    wave_height: f32,
    wave_length: f32,
    wave_direction: c_int,
    wave_speed: f32,
    visibility: f32,
    precipitation_at_ground: f32,
    thermal_climb: f32,
    sea_level_pressure: f32,
    winds: [WindLayer; WINDS],
    clouds: [CloudLayer; CLOUDS],
    /// Not counted in the size: room for an X-Plane that does not look at that.
    _spare: [[f32; 16]; 4],
}

/// The size of the structure without what is spare, bytes.
const SIZE: usize = std::mem::offset_of!(WeatherInfo, _spare);
const _: () = assert!(SIZE == 424, "the size of the SDK's structure");

/// Tells of the air.
#[derive(Debug)]
pub(crate) struct Weather {
    sim: Sim,
    get: GetWeather,
    teller: Teller,
    /// When X-Plane may be asked again.
    free: Option<Instant>,
    spent: Tally,
}

impl Weather {
    /// Waits for questions, if this X-Plane can be asked and nobody else has the port.
    pub(crate) fn open(sim: Sim) -> Option<Self> {
        let Some(get) = find(sim) else {
            sim.log("this X-Plane does not tell a plugin of its weather");
            return None;
        };
        let port = std::env::var(PORT_ENV).ok();
        let port = port.and_then(|port| port.trim().parse().ok());
        let port = port.unwrap_or(DEFAULT_PORT);
        let teller = Teller::open(port);
        let teller = teller.inspect_err(|error| {
            sim.log(&format!(
                "tells nobody of the weather: port {port}: {error}"
            ));
        });
        Some(Self {
            sim,
            get,
            teller: teller.ok()?,
            free: None,
            spent: Tally::default(),
        })
    }

    /// Answers one question, if there is one and it is time for it. Once for every frame.
    pub(crate) fn step(&mut self) {
        let began = Instant::now();
        if self.free.is_some_and(|free| began < free) {
            return;
        }
        let Some(question) = self.teller.question(began) else {
            return;
        };
        let asked = Instant::now();
        let air = self.ask(&question.point);
        let spent = asked.elapsed();
        self.teller.answer(&question, Some(&air));
        self.free = asked.checked_add(spent.saturating_mul(REST));
        self.spent.add(spent);
        if self.spent.count() == 1 {
            let known = if air.is_sound() { "known" } else { "not known" };
            self.sim.log(&format!(
                "the first question about the weather took {:.3} ms, and it is {known}",
                ms(spent)
            ));
        }
    }

    fn ask(&self, point: &Point) -> Air {
        let mut info = WeatherInfo {
            struct_size: SIZE as c_int,
            ..WeatherInfo::default()
        };
        let Point {
            latitude_deg,
            longitude_deg,
            altitude_m,
        } = *point;
        // SAFETY: X-Plane's thread, which `Sim` stands for, in its flight loop as the SDK asks;
        // the function is X-Plane's own, and the structure is larger than it says and outlives
        // the call. Any bits X-Plane writes there are numbers.
        let reported =
            unsafe { (self.get)(latitude_deg, longitude_deg, altitude_m, &raw mut info) };
        air(&info, reported != 0)
    }
}

impl Drop for Weather {
    fn drop(&mut self) {
        self.sim
            .log(&format!("asked for the weather {}", self.spent));
    }
}

/// X-Plane's function, if it has it.
fn find(_: Sim) -> Option<GetWeather> {
    // SAFETY: X-Plane's thread, which `Sim` stands for, and a string that ends and that it only
    // reads.
    let found = NonNull::new(unsafe { XPLMFindSymbol(FUNCTION.as_ptr()) })?;
    // SAFETY: X-Plane gives the address of the function by this name, and the SDK declares that
    // as here. It stays for as long as X-Plane runs.
    Some(unsafe { std::mem::transmute::<*mut c_void, GetWeather>(found.as_ptr()) })
}

fn ms(spent: Duration) -> f64 {
    spent.as_secs_f64() * 1_000.0
}

/// What X-Plane told, without the layers it left empty.
fn air(info: &WeatherInfo, is_reported: bool) -> Air {
    Air {
        is_reported,
        temperature_c: info.temperature,
        dewpoint_c: info.dewpoint,
        pressure_pa: info.pressure,
        sea_level_pa: info.sea_level_pressure,
        visibility_m: info.visibility,
        precipitation: info.precipitation,
        precipitation_at_ground: info.precipitation_at_ground,
        wind_from_deg: info.wind_direction,
        wind_m_s: info.wind_speed,
        turbulence: info.turbulence,
        winds: info.winds.map(|layer| {
            // A negative speed says that there is no such layer.
            (layer.speed >= 0.0).then_some(Wind {
                altitude_m: layer.altitude,
                from_deg: layer.direction,
                speed_m_s: layer.speed,
                gust_m_s: layer.gust_speed,
                turbulence: layer.turbulence,
            })
        }),
        clouds: info.clouds.map(|layer| {
            (layer.coverage > 0.0).then_some(Cloud {
                kind: layer.kind,
                cover: layer.coverage,
                base_m: layer.base,
                top_m: layer.top,
            })
        }),
    }
}
