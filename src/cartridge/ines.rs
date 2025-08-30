#[derive(Debug, Clone, Copy)]
pub enum NesHeader {
    INes {
        prg_rom_size: u8,
        chr_rom_size: u8,
        mapper: u8,
        has_battery: bool,
        has_trainer: bool,
        console_type: ConsoleType,
        mirroring: Mirroring,
        prg_ram_size: u8,
    },
    Nes2_0 {
        prg_rom_size: u16,
        chr_rom_size: u16,
        mapper: u16,
        submapper: u8,
        has_battery: bool,
        has_trainer: bool,
        console_type: ConsoleType,
        mirroring: Mirroring,
        prg_ram_size: u16,
        chr_ram_size: u16,
        prg_nvram_size: u16,
        chr_nvram_size: u16,
        timing: Timing,
    },
}

#[derive(Debug, Clone, Copy)]
pub enum Mirroring {
    Horizontal,
    Vertical,
    FourScreen,
}

#[derive(Debug, Clone, Copy)]
pub enum ConsoleType {
    Nes,
    VsSystem,
    PlayChoice10,
    Extended(u8),
}

// Optional timing info for NES 2.0
#[derive(Debug, Clone, Copy)]
pub enum Timing {
    NTSC,
    PAL,
    DualCompatible,
}

pub fn parse_nes_header(raw: &[u8]) -> Option<NesHeader> {
    if raw.len() < 16 || &raw[0..4] != b"NES\x1a" {
        return None;
    }

    let prg_rom_size = raw[4];
    let chr_rom_size = raw[5];

    let mirroring = if raw[6] & 0x08 != 0 {
        Mirroring::FourScreen
    } else if raw[6] & 0x01 != 0 {
        Mirroring::Horizontal
    } else {
        Mirroring::Vertical
    };
    let has_battery = raw[6] & 0x02 != 0;
    let has_trainer = raw[6] & 0x04 != 0;

    let is_nes2 = (raw[7] & 0x0c) == 0x08;
    let console_type = match raw[7] & 0x03 {
        0 => ConsoleType::Nes,
        1 => ConsoleType::VsSystem,
        2 => ConsoleType::PlayChoice10,
        3 => ConsoleType::Extended(raw[13]),
        _ => unreachable!(),
    };

    if is_nes2 {
        let mapper = ((raw[8] as u16 & 0x0f) << 8)
            | (raw[7] as u16 & 0xf0)
            | ((raw[6] as u16) >> 4);
        let submapper = (raw[8] & 0xf0) >> 4;

        let prg_rom_size = ((raw[9] as u16 & 0x0f) << 8) | prg_rom_size as u16;
        let chr_rom_size = ((raw[9] as u16 & 0xf0) << 4) | chr_rom_size as u16;

        let prg_ram_size = if raw[10] & 0x0f == 0 {
            0
        } else {
            64 << (raw[10] & 0x0f)
        };
        let prg_nvram_size = if ((raw[10] & 0xf0) >> 4) == 0 {
            0
        } else {
            64 << ((raw[10] & 0xf0) >> 4)
        };

        let chr_ram_size = if raw[11] & 0x0f == 0 {
            0
        } else {
            64 << (raw[11] & 0x0f)
        };
        let chr_nvram_size = if ((raw[11] & 0xf0) >> 4) == 0 {
            0
        } else {
            64 << ((raw[11] & 0xf0) >> 4)
        };

        let timing = match raw[12] & 0x03 {
            0 => Timing::NTSC,
            1 => Timing::PAL,
            2 | 3 => Timing::DualCompatible,
            _ => unreachable!(),
        };

        Some(NesHeader::Nes2_0 {
            prg_rom_size,
            chr_rom_size,
            mapper,
            submapper,
            has_battery,
            has_trainer,
            console_type,
            mirroring,
            prg_ram_size,
            chr_ram_size,
            prg_nvram_size,
            chr_nvram_size,
            timing,
        })
    } else {
        let mapper = (raw[7] & 0xf0) | ((raw[6] & 0xf0) >> 4);

        let prg_ram_size = raw[8];

        Some(NesHeader::INes {
            prg_rom_size,
            chr_rom_size,
            mapper,
            has_battery,
            has_trainer,
            console_type,
            mirroring,
            prg_ram_size,
        })
    }
}
