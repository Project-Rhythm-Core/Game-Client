use std::collections::HashMap;
use std::io;
use std::os::fd::AsRawFd;
use std::path::PathBuf;
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use evdev::{Device, EventSummary, InputEvent, KeyCode};
use mio::{unix::SourceFd, Events, Interest, Poll, Token, Waker};
use udev::Enumerator;

#[derive(Debug)]
enum DeviceType {
    Keyboard,
    Mouse,
    Controller,
    GenericInputDevice,
    Touchpad,
}

#[derive(Debug, Clone, Copy, Default)]
struct UdevCaps {
    keyboard: bool,
    mouse: bool,
    joystick: bool,
    keys: bool,
    touchpad: bool,
    external: bool,
}

#[derive(Debug, PartialEq)]
struct DeviceId {
    bus: u16,   // 0x03 USB, 0x18 I2C, 0x11 PS/2...
    vendor: u16,    // 0x04f3
    product: u16,   // 0x30aa 
    serial: Option<String>, // si el aparato tienen numero de seria (muchos no)
}

impl DeviceId {
    fn from_evdev(d: &Device) -> Self {
        let input_id = d.input_id();
        Self {
            bus: input_id.bus_type().0,
            vendor: input_id.vendor(),
            product: input_id.product(),
            serial: d.unique_name()
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(String::from),
        }
    }
}

#[derive(Debug)]
struct PhysicalDevice {
    key: PathBuf,
    id: DeviceId,
    name: String,
    nodes: Vec<InputNode>,
}

#[derive(Debug)]
struct InputNode {
    path: PathBuf,
    device_types: Vec<DeviceType>,
    is_candidate: bool,
}


/*
    El objetivo de este bin es poder entender y establecer una forma clara de poder acceder a los dispositivos
    y poder interactuar con ellos para lo que seria en futuro en conjunto con el sonido de una cancion en un engine
*/
fn main() {

    // 1. Obtenemos una lista de dispositivos con los que el juego podria interactuar
    let physical_devices = get_valid_physical_devices();
    println!("Dispositivos válidos detectados: {:#?}", physical_devices);

    // 2. Seleccionamos el dispositivo que queremos detectar los inputs
    let device: PhysicalDevice =  select_device(physical_devices);

    // 3. Iniciamos el hilo para escuchar el dispositivo
    handle_inputs(device);
}

fn get_valid_physical_devices() -> Vec<PhysicalDevice> {

    let mut devices: Vec<PhysicalDevice> = Vec::new();

    // Linux detection
    #[cfg(target_os = "linux")] {

        // Get udev enumerator to list all devices
        let mut enumerator = get_udev_enum();        

        for dev in enumerator.scan_devices().expect("error sanning devices") {

            let Some(path) = dev.devnode() else { continue };
            let udev_info = UdevCaps::from_device(&dev);

            let (name, has_typing_keys, device_id) = match Device::open(path) {
                Ok(d) => {
                    let device_id = DeviceId::from_evdev(&d);
                    (
                        d.name().unwrap_or_else(|| "unknown").to_string(),

                        d.supported_keys().is_some_and(|keys| {
                            (2..=11)
                                .chain(16..=25)
                                .chain(30..=38)
                                .chain(44..=50)
                                .any(|code| keys.contains(KeyCode::new(code)))
                        }),

                        device_id
                    )
                }
                Err(_) => {
                    eprintln!("No se pudo abrir el dispositivo en la ruta: {:?}", path);
                    continue;
                }
            };
            
            let node = InputNode {
                path: path.to_path_buf(),
                device_types: udev_info.device_types(has_typing_keys),
                is_candidate: udev_info.is_candidate(),
            };

            let key = UdevCaps::physical_device_key(&dev);

            match devices.iter_mut().find(|d| d.key == key) {
                Some(existing) => existing.nodes.push(node),
                None => devices.push(PhysicalDevice {
                    key,
                    id: device_id,
                    name,
                    nodes: vec![node],
                }),
            };
        }
    }

    devices
}

fn get_udev_enum() -> Enumerator {
    match udev::Enumerator::new() {
        Ok(mut enumerator) => {

            match enumerator.match_subsystem("input") {
                Ok(_) => (),
                Err(err) => println!("failed to match subsystem: {}", err) 
            };

            match enumerator.match_sysname("event*") {
                Ok(_) => (),
                Err(err) => println!("failed to match sysname: {}", err)
            };

            enumerator
        }
        Err(err) => {
            panic!("Error al crear el enumerador de dispositivos: {}", err);
        }
    }
}

impl UdevCaps {
    fn from_device(dev: &udev::Device) -> Self {
        let has = |prop: &str| dev.property_value(prop).is_some();
        Self {
            keyboard: has("ID_INPUT_KEYBOARD"),
            mouse: has("ID_INPUT_MOUSE"),
            joystick: has("ID_INPUT_JOYSTICK"),
            keys: has("ID_INPUT_KEY"),
            touchpad: has("ID_INPUT_TOUCHPAD"),
            external: dev.property_value("ID_INTEGRATION").is_some_and(|v| v == "external"),  
        }
    }

    fn is_candidate(&self) -> bool {
        self.keyboard || self.joystick || (self.keys && self.external)
    }

    fn device_types(&self, has_typing_keys: bool) -> Vec<DeviceType> {
        let mut types = Vec::new();

        if self.keyboard && !self.mouse {
            types.push(DeviceType::Keyboard);
        }

        if self.mouse || (self.mouse && self.keyboard) {
            types.push(DeviceType::Mouse);
        }

        if self.joystick {
            types.push(DeviceType::Controller);
        }

        if self.keys && self.external && has_typing_keys && !self.mouse && !self.keyboard {
            types.push(DeviceType::GenericInputDevice);
        }

        if self.touchpad {
            types.push(DeviceType::Touchpad);
        }

        types
    }

    fn physical_device_key(dev: &udev::Device) -> PathBuf {
        if let Ok(Some(usb)) = dev.parent_with_subsystem_devtype("usb", "usb_device") {
            return usb.syspath().to_path_buf();
        }

        if let Ok(Some(hid)) = dev.parent_with_subsystem("hid") {
            return hid.syspath().to_path_buf();
        }

        dev.parent()
            .and_then(|input| input.parent())
            .map(|p| p.syspath().to_path_buf())
            .unwrap_or_else(|| dev.syspath().to_path_buf())
    }
}

/// Duración del "nivel" simulado: al acabar, se cierra el hilo de input
/// como se haría al terminar la última nota de una canción.
const LEVEL_DURATION: Duration = Duration::from_secs(15);

fn handle_inputs(device: PhysicalDevice) {

    // Arrancamos el hilo de input. Mientras `input` exista, el hilo sigue vivo.
    let input = match InputThread::spawn(device) {
        Ok(input) => input,
        Err(e) => {
            eprintln!("No se pudo iniciar el hilo de input: {e}");
            return;
        }
    };

    println!("Escuchando durante {} s...", LEVEL_DURATION.as_secs());
    let mut level_end = Instant::now() + LEVEL_DURATION;
    let mut paused_at: Option<Instant> = None;

    loop {
        // En pausa: esperar sin límite (el nivel no avanza). Jugando: como mucho hasta level_end.
        let result = match paused_at {
            Some(_) => input.receiver.recv().map_err(|_| RecvTimeoutError::Disconnected),
            None => input.receiver.recv_timeout(level_end.saturating_duration_since(Instant::now())),
        };

        match result {
            Ok((node, event)) => match event.destructure() {
                EventSummary::Key(_, KeyCode::KEY_ESC, 1) => match paused_at.take() {
                    // No estaba en pausa → empieza ahora
                    None => {
                        paused_at = Some(Instant::now());
                        println!("Pausa");
                    }
                    // Estaba en pausa → retrasar el final lo que haya durado
                    Some(start) => {
                        let paused_for = start.elapsed();
                        level_end += paused_for;
                        println!("Reanudar (+{:.1} s)", paused_for.as_secs_f32());
                    }
                },

                EventSummary::Key(_, key, 1) if paused_at.is_none() => {
                    println!("[nodo {node}] {key:?} presionada @ {:?}", event.timestamp())
                }
                EventSummary::Key(_, key, 0) if paused_at.is_none() => {
                    println!("[nodo {node}] {key:?} liberada")
                }
                _ => {}
            },
            Err(RecvTimeoutError::Timeout) => { println!("Fin del nivel"); break; }
            Err(RecvTimeoutError::Disconnected) => { println!("El hilo de input se cerró por su cuenta"); break; }
        }
    }

    // Al soltar `input` se ejecuta su Drop: despierta al hilo con el Waker y espera a que acabe.
    // Aquí lo hacemos explícito con drop(), pero pasaría igual al salir de la función.
    drop(input);
    println!("Hilo de input cerrado");
}

// ─── Hilo de input: UN hilo con epoll para todos los nodos + hotplug ────────────

/// Token reservado para el socket del monitor de udev.
const UDEV_TOKEN: Token = Token(0);
/// Token reservado para el Waker: si llega, nos piden cerrar el hilo.
const STOP_TOKEN: Token = Token(1);
/// Los nodos usan tokens a partir de aquí.
const FIRST_NODE_TOKEN: usize = 2;

/// Nodos abiertos ahora mismo: token de mio → (ruta, dispositivo evdev)
type OpenNodes = HashMap<Token, (PathBuf, Device)>;

/// Manejador del hilo de input. Mientras exista, el hilo sigue escuchando;
/// al destruirse (Drop), lo cierra de forma limpia.
struct InputThread {
    /// Por aquí llegan los eventos: (id del nodo, evento)
    receiver: Receiver<(usize, InputEvent)>,
    /// Sirve para despertar el poll del hilo desde fuera y pedirle que cierre
    waker: Waker,
    /// Option para poder sacarlo con take() en el Drop (join() necesita el valor, no una referencia)
    handle: Option<JoinHandle<()>>,
}

impl InputThread {
    fn spawn(device: PhysicalDevice) -> io::Result<Self> {
        // El Poll se crea AQUÍ, en el hilo que llama, para poder crear el Waker
        // y quedárnoslo. Después el Poll se mueve al hilo nuevo.
        let poll = Poll::new()?;
        let waker = Waker::new(poll.registry(), STOP_TOKEN)?;

        let (sender, receiver) = mpsc::channel();

        let handle = std::thread::spawn(move || {
            if let Err(e) = input_loop(poll, device, sender) {
                eprintln!("El hilo de input terminó con error: {e}");
            }
        });

        Ok(Self { receiver, waker, handle: Some(handle) })
    }
}

impl Drop for InputThread {
    fn drop(&mut self) {
        // 1. Despertar el poll: verá STOP_TOKEN y saldrá del bucle
        let _ = self.waker.wake();

        // 2. Esperar a que el hilo termine de verdad (cierra sus Device al salir)
        if let Some(handle) = self.handle.take() {
            let _ = handle.join();
        }
    }
}

fn input_loop(mut poll: Poll, device: PhysicalDevice, tx: Sender<(usize, InputEvent)>) -> io::Result<()> {
    let mut events = Events::with_capacity(64);

    // 1. Monitor de udev ANTES de abrir los nodos, para no perder conexiones entre medias
    let monitor = udev::MonitorBuilder::new()?
        .match_subsystem("input")?
        .listen()?;
    poll.registry().register(&mut SourceFd(&monitor.as_raw_fd()), UDEV_TOKEN, Interest::READABLE)?;

    // 2. Abrir y registrar los nodos del aparato elegido
    let mut nodes: OpenNodes = HashMap::new();
    let mut next_token = FIRST_NODE_TOKEN;

    for node in &device.nodes {
        match Device::open(&node.path) {
            Ok(dev) => register_node(&poll, &mut nodes, &mut next_token, node.path.clone(), dev)?,
            Err(e) => eprintln!("No se pudo abrir {:?}: {e}", node.path),
        }
    }

    // 3. Bucle principal: dormir hasta que algún fd tenga datos
    loop {
        poll.poll(&mut events, None)?;

        for ev in events.iter() {
            match ev.token() {
                // Nos piden cerrar (InputThread se destruyó)
                STOP_TOKEN => return Ok(()),

                // Se conectó o desconectó algo
                UDEV_TOKEN => handle_hotplug(&monitor, &poll, &mut nodes, &mut next_token, &device.id)?,

                // Un nodo tiene eventos
                token => {
                    if !read_node(&mut nodes, token, &tx) {
                        return Ok(()); // el receptor se cerró: nadie escucha ya
                    }
                }
            }
        }
    }
}

/// Lee TODO lo pendiente de un nodo. Devuelve false si el receptor del canal ya no existe.
fn read_node(nodes: &mut OpenNodes, token: Token, tx: &Sender<(usize, InputEvent)>) -> bool {
    let Some((path, dev)) = nodes.get_mut(&token) else { return true };

    // mio avisa por flanco (edge-triggered): solo avisa cuando LLEGAN datos nuevos,
    // así que hay que vaciar el nodo hasta WouldBlock o los eventos se quedan atascados.
    loop {
        match dev.fetch_events() {
            Ok(batch) => {
                for event in batch {
                    if tx.send((token.0, event)).is_err() {
                        return false;
                    }
                }
            }
            Err(e) if e.kind() == io::ErrorKind::WouldBlock => return true,
            Err(e) => {
                // ENODEV: se desenchufó
                println!("Desconectado {path:?}: {e}");
                break;
            }
        }
    }

    // Fuera del bucle: `path` y `dev` ya no se usan, así que podemos modificar `nodes`.
    // Al soltar el Device se cierra su fd y epoll lo olvida solo.
    nodes.remove(&token);
    true
}

/// Procesa los avisos de conexión/desconexión que haya en el monitor de udev.
fn handle_hotplug(
    monitor: &udev::MonitorSocket,
    poll: &Poll,
    nodes: &mut OpenNodes,
    next_token: &mut usize,
    wanted: &DeviceId,
) -> io::Result<()> {
    // iter() vacía el socket hasta que no quedan avisos
    for uevent in monitor.iter() {
        if !uevent.sysname().to_string_lossy().starts_with("event") {
            continue; // nos llega también el inputN padre; solo nos interesan los eventN
        }
        let Some(path) = uevent.devnode().map(|p| p.to_path_buf()) else { continue };

        match uevent.event_type() {
            udev::EventType::Add => {
                // Solo nos interesa si es (otra vez) el aparato elegido
                let Ok(dev) = Device::open(&path) else { continue };
                if DeviceId::from_evdev(&dev) == *wanted {
                    println!("Conectado {path:?}");
                    register_node(poll, nodes, next_token, path, dev)?;
                }
            }
            udev::EventType::Remove => {
                let token = nodes.iter().find(|(_, (p, _))| *p == path).map(|(t, _)| *t);
                if let Some(token) = token {
                    println!("Desconectado {path:?}");
                    nodes.remove(&token);
                }
            }
            _ => {}
        }
    }
    Ok(())
}

fn register_node(
    poll: &Poll,
    nodes: &mut OpenNodes,
    next_token: &mut usize,
    path: PathBuf,
    dev: Device,
) -> io::Result<()> {
    // Sin esto, fetch_events() se quedaría bloqueado y congelaría el bucle entero
    dev.set_nonblocking(true)?;

    let token = Token(*next_token);
    *next_token += 1;

    poll.registry().register(&mut SourceFd(&dev.as_raw_fd()), token, Interest::READABLE)?;
    nodes.insert(token, (path, dev));
    Ok(())
}

fn select_device(mut devices: Vec<PhysicalDevice>) -> PhysicalDevice {

    println!("Select a physical device:");

    for (ix, dev) in devices.iter().enumerate() {
        println!("{}. {}", ix + 1, dev.name);
    }

    loop {
        let mut input = String::new();
        std::io::stdin().read_line(&mut input).expect("Error getting user input");

        match input.trim().parse::<usize>() {
            Ok(n) if n >= 1 && n <= devices.len() => return devices.swap_remove(n - 1),
            _ => println!("Escribe un numero entre 1 y {}", devices.len()),
        }
    }
}