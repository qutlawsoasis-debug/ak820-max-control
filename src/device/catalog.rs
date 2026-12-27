use serde::{Deserialize, Serialize};

pub const CONFIG_USAGE_PAGE: u16 = 0xFF68;
pub const CONFIG_USAGE: u16 = 0x0061;
pub const BULK_USAGE_PAGE: u16 = 0xFF67;
#[allow(dead_code)]
pub const BULK_USAGE: u16 = 0x0061;

/// Travel and Rapid Trigger hardware bounds in 0.01 mm units.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct RtLimits {
    /// Full key travel in 0.01 mm (e.g. 340 = 3.40 mm).
    pub travel: u16,
    pub actuation_min: u16,
    pub actuation_max: u16,
    pub actuation_default: u16,
    pub sens_min: u16,
    pub sens_max: u16,
    pub sens_default: u16,
    /// Value the firmware substitutes when stored actuation is 0 (Sonix uses 1.50 mm = 150).
    pub zero_actuation: u16,
}

impl Default for RtLimits {
    fn default() -> Self {
        Self {
            travel: 340,
            actuation_min: 10,
            actuation_max: 340,
            actuation_default: 120,
            sens_min: 8,
            sens_max: 340,
            sens_default: 16,
            zero_actuation: 150,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeviceModel {
    pub id: &'static str,
    pub name: &'static str,
    pub vid: u16,
    pub pid: u16,
    pub verified: bool,
    pub limits: RtLimits,
}

/// Supported Sonix-based Hall-Effect keyboards sharing the 0xFF68 64-byte protocol.
/// `0C45:80B1` is verified end-to-end on real hardware (AK820 MAX HE, fw v1.06).
pub const CATALOG: &[DeviceModel] = &[
    DeviceModel {
        id: "ak820max-80b1",
        name: "AJAZZ AK820 MAX HE",
        vid: 0x0C45,
        pid: 0x80B1,
        verified: true,
        limits: RtLimits {
            travel: 340,
            actuation_min: 10,
            actuation_max: 340,
            actuation_default: 120,
            sens_min: 8,
            sens_max: 340,
            sens_default: 16,
            zero_actuation: 150,
        },
    },
    DeviceModel {
        id: "ak820max-8033",
        name: "AJAZZ AK820 MAX HE (8033)",
        vid: 0x0C45,
        pid: 0x8033,
        verified: false,
        limits: RtLimits {
            travel: 330,
            actuation_min: 10,
            actuation_max: 330,
            actuation_default: 120,
            sens_min: 1,
            sens_max: 330,
            sens_default: 10,
            zero_actuation: 150,
        },
    },
    DeviceModel {
        id: "ak820max-8044",
        name: "AJAZZ AK820 MAX HE (8044)",
        vid: 0x0C45,
        pid: 0x8044,
        verified: false,
        limits: RtLimits {
            travel: 330,
            actuation_min: 10,
            actuation_max: 330,
            actuation_default: 120,
            sens_min: 1,
            sens_max: 330,
            sens_default: 10,
            zero_actuation: 150,
        },
    },
    DeviceModel {
        id: "ak820max-8070",
        name: "AJAZZ AK820 MAX HE (8070)",
        vid: 0x0C45,
        pid: 0x8070,
        verified: false,
        limits: RtLimits {
            travel: 400,
            actuation_min: 10,
            actuation_max: 400,
            actuation_default: 130,
            sens_min: 8,
            sens_max: 400,
            sens_default: 16,
            zero_actuation: 150,
        },
    },
    DeviceModel {
        id: "ak820max-809b",
        name: "AJAZZ AK820 MAX HE (809B)",
        vid: 0x0C45,
        pid: 0x809B,
        verified: false,
        limits: RtLimits {
            travel: 330,
            actuation_min: 10,
            actuation_max: 330,
            actuation_default: 120,
            sens_min: 1,
            sens_max: 330,
            sens_default: 10,
            zero_actuation: 150,
        },
    },
    DeviceModel {
        id: "ak820max-80a0",
        name: "AJAZZ AK820 MAX HE (80A0)",
        vid: 0x0C45,
        pid: 0x80A0,
        verified: false,
        limits: RtLimits {
            travel: 330,
            actuation_min: 10,
            actuation_max: 330,
            actuation_default: 120,
            sens_min: 1,
            sens_max: 330,
            sens_default: 10,
            zero_actuation: 150,
        },
    },
    DeviceModel {
        id: "ak820max-80a5",
        name: "AJAZZ AK820 MAX HE (80A5)",
        vid: 0x0C45,
        pid: 0x80A5,
        verified: false,
        limits: RtLimits {
            travel: 330,
            actuation_min: 10,
            actuation_max: 330,
            actuation_default: 120,
            sens_min: 1,
            sens_max: 330,
            sens_default: 10,
            zero_actuation: 150,
        },
    },
    DeviceModel {
        id: "ak680max-80b2",
        name: "AJAZZ AK680 MAX HE",
        vid: 0x0C45,
        pid: 0x80B2,
        verified: false,
        limits: RtLimits {
            travel: 340,
            actuation_min: 10,
            actuation_max: 340,
            actuation_default: 120,
            sens_min: 1,
            sens_max: 340,
            sens_default: 10,
            zero_actuation: 150,
        },
    },
    DeviceModel {
        id: "ak980max-8043",
        name: "AJAZZ AK980 MAX HE",
        vid: 0x0C45,
        pid: 0x8043,
        verified: false,
        limits: RtLimits {
            travel: 330,
            actuation_min: 10,
            actuation_max: 330,
            actuation_default: 120,
            sens_min: 1,
            sens_max: 330,
            sens_default: 10,
            zero_actuation: 150,
        },
    },
];

pub fn find_by_vid_pid(vid: u16, pid: u16) -> Option<&'static DeviceModel> {
    CATALOG.iter().find(|d| d.vid == vid && d.pid == pid)
}

#[allow(dead_code)]
pub fn default_model() -> &'static DeviceModel {
    &CATALOG[0]
}
