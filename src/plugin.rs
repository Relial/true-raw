use std::{thread::sleep, time::Duration};

use bunny_plugin::{PluginContext, PluginInfo, hook_cell::HookCell};
use tracing::debug;

use crate::address::Addresses;

const PLUGIN_NAME: &str = "True Raw";
const PLUGIN_VERSION: &str = env!("CARGO_PKG_VERSION");

static ADDRESSES: HookCell<Addresses> = HookCell::new();
static O_VALUES: HookCell<[u16; 14]> = HookCell::new();

fn patch_dat(addresses: &Addresses) {
    const WAIT: Duration = Duration::from_millis(100);
    loop {
        if let Some(mhfdat) = addresses.mhfdat() {
            unsafe {
                let weapon_crap = (mhfdat.wrapping_byte_add(0x65c) as *mut *mut u16).read();
                debug!("Patching weapon stuff base addr: {:?}", weapon_crap);
                let o_values: [u16; 14] = std::array::from_fn(|i| {
                    let ptr = weapon_crap.wrapping_byte_add(i * 0xe4 + 0xc);
                    let v = ptr.read();
                    ptr.write(100);
                    v
                });
                let _ = O_VALUES.set(o_values);
                break;
            }
        }
        sleep(WAIT);
    }
}

fn unpatch_dat(addresses: &Addresses) {
    if let Some(mhfdat) = addresses.mhfdat()
        && let Some(o_values) = O_VALUES.get()
    {
        unsafe {
            let weapon_crap = (mhfdat.wrapping_byte_add(0x65c) as *mut *mut u16).read();
            debug!("Unpatching weapon stuff base addr: {:?}", weapon_crap);
            for (i, v) in o_values.iter().enumerate() {
                let ptr = weapon_crap.wrapping_byte_add(i * 0xe4 + 0xc);
                ptr.write(*v);
            }
        }
    }
}

// Called once when the plugin is loaded
#[unsafe(no_mangle)]
pub extern "C" fn init(context: PluginContext) -> PluginInfo {
    tracing_subscriber::fmt()
        .without_time()
        .with_ansi(false)
        .with_max_level(context.log_level())
        .init();

    let addresses = Addresses::new(context.mhfo_info());
    std::thread::spawn(move || {
        patch_dat(&addresses);
    });
    let info = PluginInfo::new(PLUGIN_NAME, PLUGIN_VERSION);
    if ADDRESSES.set(addresses).is_err() {
        info.with_init_fail("ADDRESSES was already set before init")
    } else {
        info
    }
}

// Called every frame when the plugin's dropdown in the manager window is open
#[unsafe(no_mangle)]
pub extern "C" fn menu(_: &mut usize) {}

// Called every frame
#[unsafe(no_mangle)]
pub extern "C" fn ui(_: &mut usize) {}

// Called once per user defined autosave interval, and when the plugin is manually disabled by the user or the game is closed
#[unsafe(no_mangle)]
pub extern "C" fn save() {}

// Called when the plugin is manually disabled by the user
pub fn unload() {
    if let Some(addresses) = ADDRESSES.get() {
        unpatch_dat(addresses);
    }
    unsafe {
        ADDRESSES.drop();
        O_VALUES.drop();
    }
}
