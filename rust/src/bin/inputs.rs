use std::path::PathBuf;

use evdev::{Device, EventSummary, KeyCode};

#[derive(Debug)]
enum DeviceType {
    Keyboard,
    Mouse,
    Controller,
    GenericInputDevice
}
#[derive(Debug)]
struct DeviceInfo {
    name: String,
    path: PathBuf,
    device_types: Vec<DeviceType>,
    //attributes: Vec<(String, String)>,
    //properties: Vec<(String, String)>,
}

fn main() {

    // Detectar primero los dispositivos que sirvan para vsrg
    let devices = detect_valid_devices();
    println!("Dispositivos válidos detectados: {:#?}", devices);

    let mut device = match devices.first() {
        Some(d) => match Device::open(&d.path) {
            Ok(dev) => dev,
            Err(e) => {
                eprintln!("Error al abrir el dispositivo: {}", e);
                return;
            }
        },
        None => {
            eprintln!("No se encontraron dispositivos válidos.");
            return;
        }
    };
    
    let input_listener = std::thread::spawn(move || {
        loop {
            for event in device.fetch_events().unwrap() {
                match event.destructure() {
                    EventSummary::Key(ev, key_type, 1) => {
                        println!("Tecla {:?} presionada {:?}", key_type.code(), ev);
                    },
                    EventSummary::Key(ev, key_type, 0) => {
                        println!("Tecla {:?} liberada {:?}", key_type.code(), ev);
                    },
                    _ => println!("Evento de otro tipo: {:?}", event),
                }
            }
        }
    });

    input_listener.join().unwrap();

}
fn detect_valid_devices() -> Vec<DeviceInfo> {

    let mut devices: Vec<DeviceInfo> = Vec::new();

    // Linux detection
    #[cfg(target_os = "linux")] {

        let mut enumerator = match udev::Enumerator::new() {
            Ok(enumerator) => enumerator,
            Err(e) => {
                panic!("Error al crear el enumerador de dispositivos: {}", e);
            }
        };

        enumerator.match_subsystem("input").expect("failed to match subsystem");
        enumerator.match_sysname("event*").expect("failed to match sysname");

        for dev in enumerator.scan_devices().expect("error sanning devices") {
            let Some(path) = dev.devnode() else { continue };

            let (name, has_typing_keys) = match Device::open(path) {
                Ok(d) => {
                    (
                        d.name().unwrap_or_else(|| "unknown").to_string(),

                        d.supported_keys().is_some_and(|keys| {
                            (2..=11)
                                .chain(16..=25)
                                .chain(30..=38)
                                .chain(44..=50)
                                .any(|code| keys.contains(KeyCode::new(code)))
                        })
                    )
                }
                Err(_) => {
                    eprintln!("No se pudo abrir el dispositivo en la ruta: {:?}", path);
                    continue;
                }
            };

            let is_keyboard = dev.property_value("ID_INPUT_KEYBOARD").is_some();
            let is_mouse = dev.property_value("ID_INPUT_MOUSE").is_some();
            let is_gamepad = dev.property_value("ID_INPUT_JOYSTICK").is_some();
            let has_keys = dev.property_value("ID_INPUT_KEY").is_some();
            let is_external = dev.property_value("ID_INTEGRATION").is_some_and(|v| v == "external");

            let mut dev_types = Vec::new();

            if is_keyboard && !is_mouse {
                dev_types.push(DeviceType::Keyboard);
            }

            // if is_mouse {
            //     dev_types.push(DeviceType::Mouse);
            // }

            if is_gamepad {
                dev_types.push(DeviceType::Controller);
            }

            if has_keys && is_external && has_typing_keys && !is_mouse && !is_keyboard {
                dev_types.push(DeviceType::GenericInputDevice);
            }

            if dev_types.is_empty() {
                continue;
            }

            // let properties: Vec<(String, String)> = dev.
            //     properties()
            //     .map(|p| (
            //             p.name().to_string_lossy().into_owned(),
            //             p.value().to_string_lossy().into_owned(),
            //         )
            //     )
            //     .collect();

            // let attributes: Vec<(String, String)> = dev
            //     .attributes()
            //     .map(|a| (
            //             a.name().to_string_lossy().into_owned(),
            //             a.value().to_string_lossy().into_owned(),
            //         )
            //     )
            //     .collect();

            let device_info = DeviceInfo {
                name: name,
                path: path.to_path_buf(),
                device_types: dev_types,
                //properties: properties,
                //attributes: attributes,
            };
        
            devices.push(device_info);
        }
    }

    devices
}