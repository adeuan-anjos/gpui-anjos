use std::{
    cell::Cell,
    sync::LazyLock,
    time::{Duration, Instant},
};

use anyhow::{Context, Result};
use gpui::FrameRequestSource;
use gpui_util::ResultExt;
use windows::Win32::{
    Foundation::HWND,
    Graphics::Dwm::{DWM_TIMING_INFO, DwmFlush, DwmGetCompositionTimingInfo},
    System::Performance::QueryPerformanceFrequency,
};

static QPC_TICKS_PER_SECOND: LazyLock<u64> = LazyLock::new(|| {
    let mut frequency = 0;
    // On systems that run Windows XP or later, the function will always succeed and
    // will thus never return zero.
    unsafe { QueryPerformanceFrequency(&mut frequency).unwrap() };
    frequency as u64
});

const VSYNC_INTERVAL_THRESHOLD: Duration = Duration::from_millis(1);
const DEFAULT_VSYNC_INTERVAL: Duration = Duration::from_micros(16_666); // ~60Hz
/// Esperas curtas seguidas até concluir que o compositor parou de esperar pelo
/// monitor. Uma ou duas são normais: basta esta thread acordar um pouco antes
/// da atualização seguinte.
const SHORT_WAITS_BEFORE_FALLBACK: u32 = 3;

pub(crate) struct VSyncProvider {
    interval: Duration,
    short_waits: Cell<u32>,
    f: Box<dyn Fn() -> bool>,
}

impl VSyncProvider {
    pub(crate) fn new() -> Self {
        let interval = get_dwm_interval()
            .context("Failed to get DWM interval")
            .log_err()
            .unwrap_or(DEFAULT_VSYNC_INTERVAL);
        let f = Box::new(|| unsafe { DwmFlush().is_ok() });
        Self {
            interval,
            short_waits: Cell::new(0),
            f,
        }
    }

    pub(crate) fn wait_for_vsync(&self) -> FrameRequestSource {
        let vsync_start = Instant::now();
        let wait_succeeded = (self.f)();
        let elapsed = vsync_start.elapsed();
        // DwmFlush and DCompositionWaitForCompositorClock returns very early
        // instead of waiting until vblank when the monitor goes to sleep or is
        // unplugged (nothing to present due to desktop occlusion). We use 1ms as
        // a threshold for the duration of the wait functions and fallback to
        // Sleep() if it keeps returning before that.
        //
        // A single short wait is not that case: at 240 Hz the whole interval is
        // 4.2 ms, so waking up a little late makes the next wait legitimately
        // short. Sleeping then would skip a refresh and turn a small delay into
        // a dropped frame.
        if !wait_succeeded {
            self.short_waits.set(0);
        } else if elapsed < VSYNC_INTERVAL_THRESHOLD {
            self.short_waits.set(self.short_waits.get().saturating_add(1));
            if self.short_waits.get() < SHORT_WAITS_BEFORE_FALLBACK {
                return FrameRequestSource::NativeCallback;
            }
        } else {
            self.short_waits.set(0);
            return FrameRequestSource::NativeCallback;
        }
        log::trace!("VSyncProvider::wait_for_vsync() took less time than expected");
        std::thread::sleep(self.interval);
        FrameRequestSource::LocalSchedule
    }
}

fn get_dwm_interval() -> Result<Duration> {
    let mut timing_info = DWM_TIMING_INFO {
        cbSize: std::mem::size_of::<DWM_TIMING_INFO>() as u32,
        ..Default::default()
    };
    unsafe { DwmGetCompositionTimingInfo(HWND::default(), &mut timing_info) }?;
    let interval = retrieve_duration(timing_info.qpcRefreshPeriod, *QPC_TICKS_PER_SECOND);
    // Check for interval values that are impossibly low. A 29 microsecond
    // interval was seen (from a qpcRefreshPeriod of 60).
    if interval < VSYNC_INTERVAL_THRESHOLD {
        Ok(retrieve_duration(
            timing_info.rateRefresh.uiDenominator as u64,
            timing_info.rateRefresh.uiNumerator as u64,
        ))
    } else {
        Ok(interval)
    }
}

#[inline]
fn retrieve_duration(counts: u64, ticks_per_second: u64) -> Duration {
    let ticks_per_microsecond = ticks_per_second / 1_000_000;
    Duration::from_micros(counts / ticks_per_microsecond)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn successful_compositor_wait_reports_native_callback() {
        let provider = VSyncProvider {
            interval: Duration::ZERO,
            short_waits: Cell::new(0),
            f: Box::new(|| {
                std::thread::sleep(VSYNC_INTERVAL_THRESHOLD * 2);
                true
            }),
        };

        assert_eq!(
            provider.wait_for_vsync(),
            FrameRequestSource::NativeCallback
        );
    }

    #[test]
    fn only_repeated_short_waits_fall_back_to_the_local_schedule() {
        let provider = VSyncProvider {
            interval: Duration::ZERO,
            short_waits: Cell::new(0),
            f: Box::new(|| true),
        };

        for _ in 1..SHORT_WAITS_BEFORE_FALLBACK {
            assert_eq!(
                provider.wait_for_vsync(),
                FrameRequestSource::NativeCallback
            );
        }
        assert_eq!(provider.wait_for_vsync(), FrameRequestSource::LocalSchedule);
        assert_eq!(provider.wait_for_vsync(), FrameRequestSource::LocalSchedule);
    }

    #[test]
    fn failed_compositor_wait_reports_local_schedule_even_after_threshold() {
        let provider = VSyncProvider {
            interval: Duration::ZERO,
            short_waits: Cell::new(0),
            f: Box::new(|| {
                std::thread::sleep(VSYNC_INTERVAL_THRESHOLD * 2);
                false
            }),
        };

        assert_eq!(provider.wait_for_vsync(), FrameRequestSource::LocalSchedule);
    }
}
