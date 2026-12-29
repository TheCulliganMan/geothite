//! A closed 32px block in a service wing can hold two shelves, a
//! half-sign or a workstation. Match all four painted quadrants together.
//! The clear aisle between them remains in the original map.

const FIRST: u16 = 0x1700;
const BAYS: &[[&str; 4]] = &[
    ["clinicConsole", "clinicMonitor", "clinicKeyboard", "clinicMachineSE"],
    ["clinicMonitor", "clinicConsole", "clinicKeyboard", "clinicMachineSE"],
    ["districtTackleRackA", "districtTackleRackB", "districtTackleRackC", "districtTackleRackD"],
    ["medEcgA", "medEcgB", "medEcgE", "medEcgF"],
    ["medEcgC", "medEcgD", "medEcgG", "medEcgH"],
    ["medStorageA", "medStorageB", "medStorageE", "medStorageF"],
    ["medSupplyKitA", "medSupplyKitB", "medSupplyKitC", "medSupplyKitD"],
    ["rangerAidA", "rangerAidB", "rangerCotA", "rangerCotB"],
    ["rangerBag", "rangerCoat", "rangerShelvesBaseL", "rangerShelvesBaseR"],
    ["rangerCrownL", "rangerCrownL", "storeBread", "storeHarvest"],
    ["rangerCrownL", "rangerCrownL", "storeFlasks", "storePreserves"],
    ["rangerCrownL", "rangerCrownL", "storeHarvest", "storeBread"],
    ["rangerCrownL", "rangerCrownL", "storeLantern", "storePack"],
    ["rangerCrownL", "rangerCrownL", "storePack", "storeLantern"],
    ["rangerCrownL", "rangerCrownL", "storeRegister", "storeChime"],
    ["rangerStoveA", "rangerStoveB", "rangerAidA", "rangerAidB"],
    ["si_exam_0_0", "si_exam_1_0", "si_exam_0_1", "si_exam_1_1"],
    ["si_exam_2_0", "si_exam_3_0", "si_exam_2_1", "si_exam_3_1"],
    ["si_sign_ITEMS0", "si_sign_ITEMS1", "storeRegister", "storeChime"],
    ["si_sign_ITEMS2", "si_sign_ITEMS3", "storePack", "storeLetters"],
    ["si_sign_SUPPLIES0", "si_sign_SUPPLIES1", "storeFlasks", "storePreserves"],
    ["si_sign_SUPPLIES0", "si_sign_SUPPLIES1", "storePreserves", "storeFlowers"],
    ["si_sign_SUPPLIES2", "si_sign_SUPPLIES3", "storeLantern", "storeLetters"],
    ["si_sign_SUPPLIES2", "si_sign_SUPPLIES3", "storePack", "storeChest"],
    ["si_sign_TACKLE0", "si_sign_TACKLE1", "storeFlasks", "storeChest"],
    ["si_sign_TACKLE2", "si_sign_TACKLE3", "storeLetters", "storePreserves"],
    ["si_sign_TRAIL_KIT0", "si_sign_TRAIL_KIT1", "storeChest", "storeRolls"],
    ["si_sign_TRAIL_KIT2", "si_sign_TRAIL_KIT3", "storeFlasks", "storePreserves"],
    ["storeBread", "storeHarvest", "rangerShelvesBaseL", "rangerShelvesBaseR"],
    ["storeFlasks", "storePreserves", "rangerShelvesBaseL", "rangerShelvesBaseR"],
    ["storeHarvest", "storeBread", "rangerShelvesBaseL", "rangerShelvesBaseR"],
    ["storeLantern", "storePack", "rangerShelvesBaseL", "rangerShelvesBaseR"],
    ["storePack", "storeLantern", "rangerShelvesBaseL", "rangerShelvesBaseR"],
    ["storePack", "storeLetters", "rangerShelvesBaseL", "rangerShelvesBaseR"],
    ["storePreserves", "storeFlowers", "rangerShelvesBaseL", "rangerShelvesBaseR"],
    ["storeRegister", "storeChime", "rangerShelvesBaseL", "rangerShelvesBaseR"],
    ["capitalSchedule", "capitalBuzzerL", "capitalDrawer", "capitalBuzzerR"],
];

/// Resolve a complete, row-major set of service drawings to a visual tag.
pub fn service_bay(names: [&str; 4]) -> Option<u16> {
    let index = BAYS.iter().position(|group| *group == names)?;
    FIRST.checked_add(u16::try_from(index).ok()?)
}

/// Read the four quadrants in north-west, north-east, south-west, south-east order.
pub fn bay(tile_index: u16) -> Option<[&'static str; 4]> {
    BAYS.get(usize::from(tile_index.checked_sub(FIRST)?)).copied()
}
