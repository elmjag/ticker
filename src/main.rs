#![no_main]
#![no_std]

use panic_semihosting as _;
use rtic::app;

#[app(device = stm32f3_discovery::stm32f3xx_hal::pac, dispatchers = [EXTI1])]
mod app {
    #[derive(Copy, Clone)]
    pub enum Direction {
        WithClock,
        CounterClock,
    }

    // use cortex_m_semihosting::hprintln;
    use stm32f3_discovery::button::{self, interrupt::TriggerMode};
    use systick_monotonic::*;

    pub use stm32f3_discovery::{leds::Leds, stm32f3xx_hal, switch_hal};
    pub use switch_hal::{ActiveHigh, OutputSwitch, Switch, ToggleableOutputSwitch};

    use stm32f3xx_hal::prelude::*;
    pub use stm32f3xx_hal::{
        delay::Delay,
        gpio::{Output, PushPull, gpioe},
        hal::blocking::delay::DelayMs,
        pac,
    };

    type Led = Switch<gpioe::PEx<Output<PushPull>>, ActiveHigh>;

    #[monotonic(binds = SysTick, default = true)]
    type MyMono = Systick<100>; // 100 Hz / 10 ms granularity    

    #[shared]
    struct Shared {
        direction: Direction,
    }

    struct Blink {
        leds: [Led; 8],
        last: usize,
    }

    #[local]
    struct Local {
        blink: Blink,
    }

    #[init]
    fn init(cx: init::Context) -> (Shared, Local, init::Monotonics) {
        // enable button interrupt
        button::interrupt::enable(&cx.device.EXTI, &cx.device.SYSCFG, TriggerMode::Rising);

        // initialize user leds
        let mut rcc = cx.device.RCC.constrain();
        let mut gpioe = cx.device.GPIOE.split(&mut rcc.ahb);
        let mut leds = Leds::new(
            gpioe.pe8,
            gpioe.pe9,
            gpioe.pe10,
            gpioe.pe11,
            gpioe.pe12,
            gpioe.pe13,
            gpioe.pe14,
            gpioe.pe15,
            &mut gpioe.moder,
            &mut gpioe.otyper,
        )
        .into_array();
        leds[0].on().ok();

        let mono = Systick::new(cx.core.SYST, 12_000_000);

        blink::spawn_after(600.millis()).unwrap();

        (
            Shared {
                direction: Direction::WithClock,
            },
            Local {
                blink: Blink { leds, last: 0 },
            },
            init::Monotonics(mono),
        )
    }

    #[task(shared=[direction], local=[blink])]
    fn blink(mut cx: blink::Context) {
        let blink = cx.local.blink;

        let last = blink.last;
        let dir = cx.shared.direction.lock(|dir| *dir);
        let next = match dir {
            Direction::WithClock => (last + 1) % blink.leds.len(),
            Direction::CounterClock => {
                if last == 0 {
                    blink.leds.len() - 1
                } else {
                    last - 1
                }
            }
        };

        blink.leds[last].off().ok();
        blink.leds[next].on().ok();
        blink.last = next;

        blink::spawn_after(600.millis()).unwrap();
    }

    #[task(binds = EXTI0, shared=[direction])]
    fn btn_down(mut cx: btn_down::Context) {
        cx.shared.direction.lock(|dir| {
            *dir = match dir {
                Direction::WithClock => Direction::CounterClock,
                Direction::CounterClock => Direction::WithClock,
            }
        });

        button::interrupt::clear();
    }
}
