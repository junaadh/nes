use std::ops::{Deref, DerefMut};

/// NES master click frequency (NTSC)
/// PPU: ~5.37 MHz, CPU: ~1.79 MHz
pub const NES_CLOCK_HZ: i64 = 21_477_272 / 4;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default)]
pub struct PpuCycle(pub i64);

impl Deref for PpuCycle {
    type Target = i64;

    #[inline(always)]
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl DerefMut for PpuCycle {
    #[inline(always)]
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default)]
pub struct CpuCycle(pub i64);

impl Deref for CpuCycle {
    type Target = i64;

    #[inline(always)]
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl DerefMut for CpuCycle {
    #[inline(always)]
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default)]
pub struct NesCycle(pub i64);

impl Deref for NesCycle {
    type Target = i64;

    #[inline(always)]
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl DerefMut for NesCycle {
    #[inline(always)]
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

impl From<CpuCycle> for NesCycle {
    #[inline(always)]
    fn from(cpu: CpuCycle) -> Self {
        NesCycle(cpu.0 * 3)
    }
}

impl From<PpuCycle> for NesCycle {
    #[inline(always)]
    fn from(ppu: PpuCycle) -> Self {
        NesCycle(ppu.0)
    }
}

impl From<NesCycle> for CpuCycle {
    #[inline(always)]
    fn from(nes: NesCycle) -> Self {
        CpuCycle(nes.0 / 3)
    }
}

impl From<NesCycle> for PpuCycle {
    #[inline(always)]
    fn from(nes: NesCycle) -> Self {
        PpuCycle(nes.0)
    }
}

pub fn ms_to_nes_cycle(ms: f64) -> NesCycle {
    let cycles = (NES_CLOCK_HZ as f64 / 1000.0 * ms) as i64;
    NesCycle(cycles)
}

pub const PPU_SCANLINE_CYCLE: PpuCycle = PpuCycle(341);
