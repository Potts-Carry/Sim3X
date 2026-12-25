use super::*;

#[test]
fn the_ids_are_those_that_were_fixed_for_good() {
    let ids = UnitId::ALL.map(UnitId::as_str);
    let fixed = [
        "navigator",
        "second_radio",
        "transponder",
        "audio_panel",
        "standby",
    ];
    assert_eq!(ids, fixed);
}

#[test]
fn an_id_leads_back_to_its_unit() {
    for unit in UnitId::ALL {
        assert_eq!(UnitId::named(unit.as_str()), Some(unit));
    }
}

#[test]
fn a_name_that_is_no_id_belongs_to_no_unit() {
    for name in ["", "Navigator", " navigator", "navigator.", "radio"] {
        assert_eq!(UnitId::named(name), None, "{name:?}");
    }
}
