use evdev::Device;



fn main() {
    use evdev::Device;

    let device = detect_device();

    let supported_events = Device::supported_keys(&device)
        .map_or(false, 
                |keys| keys.contains(evdev::KeyCode::KEY_ENTER));

    let unique_name = device.name().expect("fallo al obtener el nombre unico");

    println!("Nombre único del dispositivo: {}", unique_name);
    
    println!("El dispositivo soporta la tecla ENTER: {}", supported_events);
}
fn detect_device() -> Device {

    let mut is_detected = false;
    let mut device: Option<Device> = None;
    let mut device_number = 0;

    while !is_detected {
        let path = format!("/dev/input/event{}", device_number);
        device = match Device::open(&path) {
            Ok(d) => Some(d),
            Err(_) => {
                println!("No se pudo abrir el dispositivo en la ruta: {}", path);
                None
            }
        };

        let d = device.as_ref().unwrap();

        let name = d.name().unwrap();

        println!("nombre del dispositivo en la ruta {}: {}", path, name);
        if d.supported_keys().map_or(false, |keys| keys.contains(evdev::KeyCode::KEY_ENTER)) {
            println!("Dispositivo detectado en la ruta: {} \n", path);
            //is_detected = true;
        } else {
            println!("El dispositivo en la ruta {} no soporta la tecla ENTER \n", path);
        }

        if is_detected {
            if device.is_none() {
                panic!("No se pudo detectar un dispositivo que soporte la tecla ENTER");
            }
        } else {
            device_number += 1;
        }
    }

    device.unwrap()
}