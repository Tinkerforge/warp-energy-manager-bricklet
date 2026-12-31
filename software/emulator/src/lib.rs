use std::ptr::addr_of_mut;
use virtual_bricklet::esp_part::prelude::*;
use virtual_bricklet::meter::{Meter, Model};
use virtual_bricklet::wem::WEM;
use virtual_bricklet::Hardware;

#[repr(C)]
#[derive(Default)]
struct HardwareState {
    contactor: bool,
    relay: bool,
    led: [u8; 3],
}

extern "C" {
    static mut sim_inputs: [u8; 2];

    fn sim_get_state(state: *mut HardwareState);
}

fn inputs() -> &'static mut [u8; 2] {
    unsafe { &mut *addr_of_mut!(sim_inputs) }
}

struct EnergyManager {
    meter: Meter,
    current_ma: i32,
}

impl Default for EnergyManager {
    fn default() -> Self {
        Self {
            meter: Meter::new(Model::Sdm630),
            current_ma: 0,
        }
    }
}

impl Hardware for EnergyManager {
    const NAME: &'static str = "warp_energy_manager";
    const UID: u32 = 183_905; // WEM;

    fn reset(&mut self) {
        self.meter.cancel_response();
    }

    fn update(&mut self, now_ms: u64) {
        self.meter
            .update(now_ms, [self.current_ma as f32 / 1000.0; 3]);

        WEM.with_borrow_mut(|wem| wem.rtc.update(now_ms));
    }

    fn before_tick(&mut self, now_ms: u64) {
        self.meter.send_to_firmware(now_ms);
    }

    fn after_tick(&mut self, now_ms: u64) {
        self.meter.receive_from_firmware(now_ms);
    }

    fn input(&mut self, input: &str) {
        let Some((name, value)) = set_value(input) else {
            return;
        };

        match name {
            "input-3" => inputs()[0] = value as u8,
            "input-4" => inputs()[1] = value as u8,
            "current" => self.current_ma = value as i32,
            _ => {
                self.meter.input(name, value);
                WEM.with_borrow_mut(|wem| wem.input(name, value));
            }
        }
    }

    fn state(&self, state: State) -> State {
        let mut hardware = HardwareState::default();
        unsafe { sim_get_state(&mut hardware) };

        let inputs = inputs();
        let state = state
            .set("input-3", inputs[0])
            .set("input-4", inputs[1])
            .set("contactor", hardware.contactor as u8)
            .set("relay-1", hardware.relay as u8)
            .set("led-rgb", hardware.led.map(|x| x.to_string()).join(","))
            .set("current", self.current_ma);

        WEM.with_borrow(|wem| wem.state(self.meter.state(state)))
    }
}

virtual_bricklet::export_bricklet!(EnergyManager);
