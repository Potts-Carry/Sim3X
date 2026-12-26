//! The two datagrams. Numbers are little-endian; what is not known is not a number.

#[cfg(test)]
pub(crate) mod tests;

use crate::air::{Air, CLOUDS, Cloud, Point, WINDS, Wind};

/// How a question and an answer begin: what they are, and in which version.
const QUESTION: [u8; 4] = *b"AQ\0\x01";
const ANSWER: [u8; 4] = *b"AA\0\x01";
/// The bytes of a question. An answer has its beginning, the number, a byte that says whether
/// there is anything, and that.
pub(crate) const QUESTION_LENGTH: usize = 32;
const WIND: usize = 5;
const CLOUD: usize = 4;
const FIGURES: usize = 10;
const NUMBERS: usize = FIGURES + WINDS * WIND + CLOUDS * CLOUD;
pub(crate) const ANSWER_LENGTH: usize = 9 + NUMBERS * 4;

/// What the byte says: nothing is known, it was reckoned, it was reported.
const UNKNOWN: u8 = 0;
const RECKONED: u8 = 1;
const REPORTED: u8 = 2;

pub(crate) fn question(number: u32, point: &Point) -> Vec<u8> {
    let mut datagram = Vec::with_capacity(QUESTION_LENGTH);
    datagram.extend(QUESTION);
    datagram.extend(number.to_le_bytes());
    for value in [point.latitude_deg, point.longitude_deg, point.altitude_m] {
        datagram.extend(value.to_le_bytes());
    }
    datagram
}

/// The number and the point of a question, if it is one and there is such a point.
pub(crate) fn read_question(datagram: &[u8]) -> Option<(u32, Point)> {
    let mut rest = datagram.strip_prefix(&QUESTION)?;
    let number = u32::from_le_bytes(take(&mut rest)?);
    let mut next = || Some(f64::from_le_bytes(take(&mut rest)?));
    let point = Point {
        latitude_deg: next()?,
        longitude_deg: next()?,
        altitude_m: next()?,
    };
    (rest.is_empty() && point.is_sound()).then_some((number, point))
}

pub(crate) fn answer(number: u32, air: Option<&Air>) -> Vec<u8> {
    let mut datagram = Vec::with_capacity(ANSWER_LENGTH);
    datagram.extend(ANSWER);
    datagram.extend(number.to_le_bytes());
    let Some(air) = air.filter(|air| air.is_sound()) else {
        datagram.push(UNKNOWN);
        return datagram;
    };
    datagram.push(if air.is_reported { REPORTED } else { RECKONED });
    let mut put = |values: &[f32]| {
        for value in values {
            datagram.extend(value.to_le_bytes());
        }
    };
    put(&[
        air.temperature_c,
        air.dewpoint_c,
        air.pressure_pa,
        air.sea_level_pa,
        air.visibility_m,
        air.precipitation,
        air.precipitation_at_ground,
        air.wind_from_deg,
        air.wind_m_s,
        air.turbulence,
    ]);
    for wind in &air.winds {
        put(&wind.map_or([f32::NAN; WIND], |wind| {
            [
                wind.altitude_m,
                wind.from_deg,
                wind.speed_m_s,
                wind.gust_m_s,
                wind.turbulence,
            ]
        }));
    }
    for cloud in &air.clouds {
        put(&cloud.map_or([f32::NAN; CLOUD], |cloud| {
            [cloud.kind, cloud.cover, cloud.base_m, cloud.top_m]
        }));
    }
    datagram
}

/// The number of an answer, and the air if it is known. None if it is no answer at all.
pub(crate) fn read_answer(datagram: &[u8]) -> Option<(u32, Option<Air>)> {
    let mut rest = datagram.strip_prefix(&ANSWER)?;
    let number = u32::from_le_bytes(take(&mut rest)?);
    let [known] = take(&mut rest)?;
    if known == UNKNOWN {
        return rest.is_empty().then_some((number, None));
    }
    if !matches!(known, RECKONED | REPORTED) || rest.len() != NUMBERS * 4 {
        return None;
    }
    let air = air(rest, known == REPORTED)?;
    Some((number, Some(air).filter(Air::is_sound)))
}

fn air(mut rest: &[u8], is_reported: bool) -> Option<Air> {
    let mut next = || Some(f32::from_le_bytes(take(&mut rest)?));
    let mut air = Air {
        is_reported,
        temperature_c: next()?,
        dewpoint_c: next()?,
        pressure_pa: next()?,
        sea_level_pa: next()?,
        visibility_m: next()?,
        precipitation: next()?,
        precipitation_at_ground: next()?,
        wind_from_deg: next()?,
        wind_m_s: next()?,
        turbulence: next()?,
        ..Air::default()
    };
    for place in &mut air.winds {
        let values = [next()?, next()?, next()?, next()?, next()?];
        let [altitude_m, from_deg, speed_m_s, gust_m_s, turbulence] = values;
        *place = is_known(&values).then_some(Wind {
            altitude_m,
            from_deg,
            speed_m_s,
            gust_m_s,
            turbulence,
        });
    }
    for place in &mut air.clouds {
        let values = [next()?, next()?, next()?, next()?];
        let [kind, cover, base_m, top_m] = values;
        *place = is_known(&values).then_some(Cloud {
            kind,
            cover,
            base_m,
            top_m,
        });
    }
    Some(air)
}

fn is_known(values: &[f32]) -> bool {
    values.iter().all(|value| value.is_finite())
}

/// Takes the next bytes from the front of `rest`.
fn take<const N: usize>(rest: &mut &[u8]) -> Option<[u8; N]> {
    let (bytes, behind) = rest.split_first_chunk::<N>()?;
    *rest = behind;
    Some(*bytes)
}
