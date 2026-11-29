use evdev::Device;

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
    path: String,
    device_types: Vec<DeviceType>,
}

fn main() {

    // Detectar primero los dispositivos que sirvan para vsrg
    let devices = detect_valid_devices();

    println!("Dispositivos válidos detectados: {:#?}", devices);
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

            let name = match Device::open(path) {
                Ok(d) => d.name().unwrap_or_else(|| "unknown").to_string(),
                Err(_) => {
                    eprintln!("No se pudo abrir el dispositivo en la ruta: {:?}", path);
                    continue;
                }
            };

            let is_keyboard = dev.property_value("ID_INPUT_KEYBOARD").is_some();
            let is_mouse = dev.property_value("ID_INPUT_MOUSE").is_some();
            let is_gamepad = dev.property_value("ID_INPUT_JOYSTICK").is_some();
            let has_keys = dev.property_value("ID_INPUT_KEY").is_some();

            let mut dev_types = Vec::new();

            if is_keyboard {
                dev_types.push(DeviceType::Keyboard);
            }

            if is_mouse {
                dev_types.push(DeviceType::Mouse);
            }

            if is_gamepad {
                dev_types.push(DeviceType::Controller);
            }

            if has_keys {
                dev_types.push(DeviceType::GenericInputDevice);
            }

            if dev_types.is_empty() {
                continue;
            }
            
            let device_info = DeviceInfo {
                name: name,
                path: path.to_string_lossy().to_string(),
                device_types: dev_types,
            };
        
            devices.push(device_info);
        }
    }

    devices
}