#![no_std]
#![no_main]

// A standalone consumer: no global allocator, test harness or host dev-dependencies.
use acton_ern::{ErnParseError, ErnRef};
use core::hint::black_box;

#[panic_handler]
fn panic(_: &core::panic::PanicInfo<'_>) -> ! {
    #[cfg(target_arch = "wasm32")]
    core::arch::wasm32::unreachable();
    #[cfg(not(target_arch = "wasm32"))]
    loop {
        core::hint::spin_loop();
    }
}

// Keep the code reachable when linking a bare-metal binary. The same entry
// point returns 1 on success when called from the WebAssembly smoke test.
#[unsafe(no_mangle)]
pub extern "C" fn check_ern() -> u32 {
    let base = black_box("ern:fleet:devices:team:air_sensor_01h455vb4pex5vsknk084sn02q");
    let text = black_box("ern:fleet:devices:team:air_sensor_01h455vb4pex5vsknk084sn02q/zone/temp");
    let invalid = black_box("ern:fleet:devices:team:air_sensor");
    let Ok(sensor) = ErnRef::parse(base) else {
        return 0;
    };
    let Ok(reading) = ErnRef::try_from(text) else {
        return 0;
    };
    u32::from(
        sensor < reading
            && reading.is_child_of(&sensor)
            && reading.parent().and_then(|zone| zone.parent()) == Some(sensor)
            && reading.name() == "air_sensor"
            && reading.parts().eq(["zone", "temp"])
            && ErnRef::parse(invalid) == Err(ErnParseError::InvalidRoot),
    )
}
