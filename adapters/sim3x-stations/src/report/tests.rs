use sim3x_avionics::demo::point;

use super::*;

/// The second of July 2026, 13:46.
const UTC_S: f64 = 1_783_000_000.0;

fn reading() -> Reading {
    Reading {
        wind_from_deg: 226.0,
        wind_kt: 20.0,
        gust_kt: 22.0,
        visibility_m: 4_828.0,
        sea_level_pa: 101_000.0,
        temperature_c: 14.6,
        dewpoint_c: -2.0,
        falling: None,
        clouds: Vec::new(),
    }
}

fn layer(cover: SkyCover, base_ft: f64) -> CloudLayer {
    CloudLayer { cover, base_ft }
}

#[test]
fn a_report_is_in_the_code_it_is_sent_in() {
    let station = point("KTST", PointKind::Airport, 0.0, 0.0);
    let mut reading = reading();
    let clear = reading.report(&station, UTC_S);
    assert_eq!(
        clear.text,
        "METAR KTST 021346Z AUTO 23020KT 3SM CLR 15/M02 A2983"
    );
    assert_eq!((clear.ceiling_ft, clear.gust_kt), (None, None));
    reading.gust_kt = 31.0;
    reading.falling = Some(Precipitation::HeavyRain);
    reading.clouds = vec![
        layer(SkyCover::Scattered, 1_200.0),
        layer(SkyCover::Broken, 2_500.0),
        layer(SkyCover::Overcast, 9_000.0),
    ];
    let wet = reading.report(&station, UTC_S);
    let said = "23020G31KT 3SM +RA SCT012 BKN025 OVC090 15/M02";
    assert!(wet.text.contains(said), "{}", wet.text);
    // The sky is covered from the lowest clouds on that take more than half of it.
    assert_eq!((wet.ceiling_ft, wet.gust_kt), (Some(2_500.0), Some(31.0)));
}

#[test]
fn a_calm_has_no_direction_and_a_far_view_no_end() {
    let station = point("KTST", PointKind::Airport, 0.0, 0.0);
    let still = Reading {
        wind_kt: 1.0,
        visibility_m: 60_000.0,
        ..reading()
    };
    let report = still.report(&station, UTC_S);
    assert!(
        report.text.contains(" 00000KT 10SM CLR "),
        "{}",
        report.text
    );
    assert_eq!((report.wind_deg, report.visibility_sm), (None, Some(10.0)));
    let forecast = still.forecast(&station, UTC_S);
    assert_eq!(forecast.text, "TAF KTST 021346Z 0213/0313 00000KT P6SM SKC");
}
