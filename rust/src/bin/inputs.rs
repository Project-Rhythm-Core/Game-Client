use evdev::{Device, KeyCode, RelativeAxisCode, AbsoluteAxisCode};

#[derive(Debug)]
struct DeviceInfo {
    name: String,
    path: String,
    device_type: String,
}

fn main() {

    // Detectar primero los dispositivos que sirvan para vsrg
    let devices = detect_valid_devices();

    println!("Dispositivos válidos detectados: {:#?}", devices);

    // let supported_events = Device::supported_keys(&device)
    //     .map_or(false, 
    //             |keys| keys.contains(evdev::KeyCode::KEY_ENTER));

    // let unique_name = device.name().expect("fallo al obtener el nombre unico");

    // println!("Nombre único del dispositivo: {}", unique_name);
    
    // println!("El dispositivo soporta la tecla ENTER: {}", supported_events);
}

fn detect_valid_devices() -> Vec<DeviceInfo> {

    let mut devices: Vec<DeviceInfo> = Vec::new();

    // Linux detection
    #[cfg(target_os = "linux")] {


        let max_number_events = match std::process::Command::new("ls")
            .arg("/dev/input")
            .output() {
                Ok(output) => {
                    match str::from_utf8(&output.stdout) {
                        Ok(s) => {
                            s.split_whitespace()
                            .filter(|e| e.starts_with("event"))
                            .count()
                        }
                        Err(_) => {
                            panic!("fallo al convertir la salida del comando ls a UTF-8");
                        }
                    }
                }
                Err(_) => {
                    panic!("fallo al ejecutar el comando ls");
                }
            };

        println!("Dispositivos detectados: {:?}", max_number_events);

        for device_number in 0..max_number_events {

            let device = match Device::open(format!("/dev/input/event{}", device_number)) {
                Ok(d) => d,
                Err(_) => {
                    println!("No se pudo abrir el dispositivo en la ruta: /dev/input/event{}", device_number);
                    continue;
                }
            };


            // Detectar si el dispositivo es un teclado
            let is_keyboard = device
                .supported_keys()
                .map_or(
                    false,
                    |keys| (1..32).all(
                        |code| keys.contains(KeyCode::new(code))
                    )
                );
            
            // Detectar si el dispositivo es un mouse
            let is_mouse = device
                .supported_relative_axes()
                .map_or(
                    false,
                    |axes| axes.contains(RelativeAxisCode::REL_WHEEL)
                );

            // Detectar si el dispositivo es un control
            let is_controller = device
                .supported_absolute_axes()
                .map_or(false,
                    |axes| axes.contains(AbsoluteAxisCode::ABS_X));

            let device_type =  if is_keyboard {
                "keyboard"
            } else if is_mouse {
                "mouse"
            } else if is_controller {
                "controller"
            } else {
                "unknown"
            };

            let device_info = DeviceInfo {
                name: device.name().unwrap_or("unknown").to_string(),
                path: format!("/dev/input/event{}", device_number),
                device_type: device_type.to_string(),
            };

            if device_type != "unknown" {
                devices.push(device_info);
            }
        };
    }

    devices
}