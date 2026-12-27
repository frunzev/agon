pub const SERVICE_LOOKUP: &str = "mach-lookup";
pub const DRIVER_OPENING: &str = "iokit-open-user-client";
const MICROPHONE_USE: &str = "device-microphone";
const CAMERA_USE: &str = "device-camera";
const EVERY_DEVICE: &str = "";

#[derive(Clone, Copy, Debug)]
pub struct Doorway {
    pub operation: &'static str,
    pub name: &'static str,
}

#[derive(Clone, Copy, Debug)]
pub struct ComputerPart {
    pub description: &'static str,
    pub doorways: &'static [Doorway],
}

pub const COMPUTER_PARTS: [ComputerPart; 6] = [
    ComputerPart {
        description: "the picture of the screen",
        doorways: &[
            service("com.apple.windowserver"),
            service("com.apple.windowserver.active"),
            service("com.apple.CARenderServer"),
            service("com.apple.replayd"),
            service("com.apple.screencaptureui"),
        ],
    },
    ComputerPart {
        description: "the keyboard and the mouse",
        doorways: &[
            service("com.apple.windowserver.active"),
            service("com.apple.iohideventsystem"),
            driver("IOHIDParamUserClient"),
            driver("IOHIDLibUserClient"),
            driver("IOHIDResourceDeviceUserClient"),
        ],
    },
    ComputerPart {
        description: "the windows of other apps",
        doorways: &[
            service("com.apple.axserver"),
            service("com.apple.testmanagerd"),
            service("com.apple.testmanagerd.control"),
        ],
    },
    ComputerPart {
        description: "the clipboard",
        doorways: &[service("com.apple.pasteboard.1")],
    },
    ComputerPart {
        description: "the microphone",
        doorways: &[device(MICROPHONE_USE)],
    },
    ComputerPart {
        description: "the camera",
        doorways: &[device(CAMERA_USE)],
    },
];

const fn service(name: &'static str) -> Doorway {
    Doorway {
        operation: SERVICE_LOOKUP,
        name,
    }
}

const fn driver(name: &'static str) -> Doorway {
    Doorway {
        operation: DRIVER_OPENING,
        name,
    }
}

const fn device(operation: &'static str) -> Doorway {
    Doorway {
        operation,
        name: EVERY_DEVICE,
    }
}

pub fn list_doorways(operation: &str) -> Vec<Doorway> {
    let mut doorways = Vec::new();
    for part in COMPUTER_PARTS {
        for doorway in part.doorways {
            if doorway.operation == operation {
                doorways.push(*doorway);
            }
        }
    }
    doorways
}
