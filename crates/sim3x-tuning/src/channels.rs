//! How the double knob goes through the channels.

#[cfg(test)]
mod tests;

use sim3x_lines::{ComChannel, ComSpacing, NavChannel};

/// The whole megahertz of the band for speech.
const COM_MHZ: [i64; 2] = [118, 136];
/// The whole megahertz of the band for navigation.
const NAV_MHZ: [i64; 2] = [108, 117];
/// The wide channels for speech lie so far apart, kilohertz.
const COM_STEP: i64 = 25;
/// Names of channels in each of these steps.
const NAMES: i64 = 4;
/// The channels for navigation lie so far apart, kilohertz. Assumed.
const NAV_STEP: i64 = 50;

/// The outer knob: `channel` with its whole megahertz turned.
pub fn com_by_megahertz(channel: ComChannel, clicks: i32) -> ComChannel {
    ComChannel::new(by_megahertz(channel.khz(), clicks, COM_MHZ)).unwrap_or(channel)
}

/// The inner knob: the channel `clicks` further within its megahertz.
pub fn com_by_channel(channel: ComChannel, clicks: i32, spacing: ComSpacing) -> ComChannel {
    let turned = match spacing {
        ComSpacing::Wide => by_step(channel.khz(), clicks, COM_STEP),
        ComSpacing::Narrow => by_name(channel.khz(), clicks),
    };
    ComChannel::new(turned).unwrap_or(channel)
}

/// The outer knob: `channel` with its whole megahertz turned.
pub fn nav_by_megahertz(channel: NavChannel, clicks: i32) -> NavChannel {
    NavChannel::new(by_megahertz(channel.khz(), clicks, NAV_MHZ)).unwrap_or(channel)
}

/// The inner knob: the channel `clicks` further within its megahertz.
pub fn nav_by_channel(channel: NavChannel, clicks: i32) -> NavChannel {
    NavChannel::new(by_step(channel.khz(), clicks, NAV_STEP)).unwrap_or(channel)
}

/// Past an end of the band it goes on at the other one. Assumed.
fn by_megahertz(khz: u32, clicks: i32, [first, last]: [i64; 2]) -> u32 {
    let span = last - first + 1;
    let mhz = first + (i64::from(khz / 1_000) - first + i64::from(clicks)).rem_euclid(span);
    whole(mhz * 1_000 + i64::from(khz % 1_000))
}

/// Goes round within the megahertz. From between two steps the first click goes to the
/// neighbour.
fn by_step(khz: u32, clicks: i32, step: i64) -> u32 {
    let within = i64::from(khz % 1_000);
    let start = if clicks < 0 {
        within + (step - within % step) % step
    } else {
        within - within % step
    };
    let turned = (start + i64::from(clicks) * step).rem_euclid(1_000);
    whole(i64::from(khz / 1_000) * 1_000 + turned)
}

/// Goes round within the megahertz through every name of a channel: in each 25 kHz that of the
/// wide one and those of the three narrow ones, 5 kHz apart.
fn by_name(khz: u32, clicks: i32) -> u32 {
    let within = i64::from(khz % 1_000);
    let nth = within / COM_STEP * NAMES + within % COM_STEP / 5;
    let turned = (nth + i64::from(clicks)).rem_euclid(1_000 / COM_STEP * NAMES);
    whole(i64::from(khz / 1_000) * 1_000 + turned / NAMES * COM_STEP + turned % NAMES * 5)
}

fn whole(khz: i64) -> u32 {
    u32::try_from(khz).unwrap_or(0)
}
