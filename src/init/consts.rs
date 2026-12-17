// src/consts.rs

// Размеры панели
pub const ILI9488_TFTWIDTH: i16 = 480;
pub const ILI9488_TFTHEIGHT: i16 = 320;

// Команды
pub const ILI9488_NOP: u8 = 0x00;
pub const ILI9488_SWRESET: u8 = 0x01;
pub const ILI9488_RDDID: u8 = 0x04;
pub const ILI9488_RDDST: u8 = 0x09;

pub const ILI9488_SLPIN: u8 = 0x10;
pub const ILI9488_SLPOUT: u8 = 0x11;
pub const ILI9488_PTLON: u8 = 0x12;
pub const ILI9488_NORON: u8 = 0x13;

pub const ILI9488_RDMODE: u8 = 0x0A;
pub const ILI9488_RDMADCTL: u8 = 0x0B;
pub const ILI9488_RDPIXFMT: u8 = 0x0C;
pub const ILI9488_RDIMGFMT: u8 = 0x0D;
pub const ILI9488_RDSELFDIAG: u8 = 0x0F;

pub const ILI9488_INVOFF: u8 = 0x20;
pub const ILI9488_INVON: u8 = 0x21;
pub const ILI9488_GAMMASET: u8 = 0x26;
pub const ILI9488_DISPOFF: u8 = 0x28;
pub const ILI9488_DISPON: u8 = 0x29;

pub const ILI9488_CASET: u8 = 0x2A;
pub const ILI9488_PASET: u8 = 0x2B;
pub const ILI9488_RAMWR: u8 = 0x2C;
pub const ILI9488_RAMRD: u8 = 0x2E;

pub const ILI9488_PTLAR: u8 = 0x30;
pub const ILI9488_MADCTL: u8 = 0x36;
pub const ILI9488_PIXFMT: u8 = 0x3A;

pub const ILI9488_FRMCTR1: u8 = 0xB1;
pub const ILI9488_FRMCTR2: u8 = 0xB2;
pub const ILI9488_FRMCTR3: u8 = 0xB3;
pub const ILI9488_INVCTR: u8 = 0xB4;
pub const ILI9488_DFUNCTR: u8 = 0xB6;

pub const ILI9488_PWCTR1: u8 = 0xC0;
pub const ILI9488_PWCTR2: u8 = 0xC1;
pub const ILI9488_PWCTR3: u8 = 0xC2;
pub const ILI9488_PWCTR4: u8 = 0xC3;
pub const ILI9488_PWCTR5: u8 = 0xC4;
pub const ILI9488_VMCTR1: u8 = 0xC5;
pub const ILI9488_VMCTR2: u8 = 0xC7;

pub const ILI9488_RDID1: u8 = 0xDA;
pub const ILI9488_RDID2: u8 = 0xDB;
pub const ILI9488_RDID3: u8 = 0xDC;
pub const ILI9488_RDID4: u8 = 0xDD;

pub const ILI9488_GMCTRP1: u8 = 0xE0;
pub const ILI9488_GMCTRN1: u8 = 0xE1;

// Цвета
pub const ILI9488_BLACK: u16 = 0x0000;
pub const ILI9488_NAVY: u16 = 0x000F;
pub const ILI9488_DARKGREEN: u16 = 0x03E0;
pub const ILI9488_DARKCYAN: u16 = 0x03EF;
pub const ILI9488_MAROON: u16 = 0x7800;
pub const ILI9488_PURPLE: u16 = 0x780F;
pub const ILI9488_OLIVE: u16 = 0x7BE0;
pub const ILI9488_LIGHTGREY: u16 = 0xC618;
pub const ILI9488_DARKGREY: u16 = 0x7BEF;
pub const ILI9488_BLUE: u16 = 0x001F;
pub const ILI9488_GREEN: u16 = 0x07E0;
pub const ILI9488_CYAN: u16 = 0x07FF;
pub const ILI9488_RED: u16 = 0xF800;
pub const ILI9488_MAGENTA: u16 = 0xF81F;
pub const ILI9488_YELLOW: u16 = 0xFFE0;
pub const ILI9488_WHITE: u16 = 0xFFFF;
pub const ILI9488_ORANGE: u16 = 0xFD20;
pub const ILI9488_GREENYELLOW: u16 = 0xAFE5;
pub const ILI9488_PINK: u16 = 0xF81F;

pub const HH: i16 = 3;