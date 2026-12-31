//! The designs of the library. Written by `scripts/designs.py`, do not edit.
//!
//! fixed-colour: this is where a theme gets its colours from

use super::Design;

pub(super) const ALL: [Design; 28] = [
    Design::new(
        "solarized-light",
        "Solarized",
        false,
        [
            0xee_e8d5, 0xfd_f6e3, 0x07_3642, 0x54_686f, 0xd9_d2be, 0x26_8bd2, 0xf6_e9d0, 0x0e_6f0e,
            0x85_4f00, 0xb0_2719,
        ],
    ),
    Design::new(
        "solarized-dark",
        "Solarized",
        true,
        [
            0x00_252e, 0x00_2b36, 0x9e_aaaa, 0x9c_a9ab, 0x0e_4a59, 0x26_8bd2, 0x08_404f, 0x6c_cb5f,
            0xfc_e100, 0xff_99a4,
        ],
    ),
    Design::new(
        "nord-light",
        "Nord",
        false,
        [
            0xd8_dee9, 0xec_eff4, 0x2e_3440, 0x4c_566a, 0xcd_d3de, 0x5e_81ac, 0xc9_d5e6, 0x0c_620c,
            0x7e_4a00, 0xa7_2518,
        ],
    ),
    Design::new(
        "nord-dark",
        "Nord",
        true,
        [
            0x24_2933, 0x2e_3440, 0xec_eff4, 0xd8_dee9, 0x43_4c5e, 0x88_c0d0, 0x4c_566a, 0x6c_cb5f,
            0xfc_e100, 0xff_99a4,
        ],
    ),
    Design::new(
        "gruvbox-light",
        "Gruvbox",
        false,
        [
            0xeb_dbb2, 0xfb_f1c7, 0x3c_3836, 0x66_5c54, 0xd5_c4a1, 0xaf_3a03, 0xf2_e5bc, 0x0c_620c,
            0x7e_4a00, 0xa7_2518,
        ],
    ),
    Design::new(
        "gruvbox-dark",
        "Gruvbox",
        true,
        [
            0x1d_2021, 0x28_2828, 0xeb_dbb2, 0xbd_ae93, 0x50_4945, 0xfe_8019, 0x34_3230, 0x6c_cb5f,
            0xfc_e100, 0xff_99a4,
        ],
    ),
    Design::new(
        "dracula-light",
        "Dracula",
        false,
        [
            0xf0_ecdb, 0xff_fbeb, 0x1f_1f1f, 0x6c_664b, 0xdf_dac8, 0x64_4ac9, 0xf1_eee7, 0x0e_6f0e,
            0x8d_5400, 0xb0_2719,
        ],
    ),
    Design::new(
        "dracula-dark",
        "Dracula",
        true,
        [
            0x21_222c, 0x28_2a36, 0xf8_f8f2, 0xcb_d0db, 0x44_475a, 0xbd_93f9, 0x44_475a, 0x6c_cb5f,
            0xfc_e100, 0xff_99a4,
        ],
    ),
    Design::new(
        "catppuccin-light",
        "Catppuccin",
        false,
        [
            0xdc_e0e8, 0xef_f1f5, 0x4c_4f69, 0x5c_5f77, 0xcc_d0da, 0x88_39ef, 0xe1_e4ea, 0x0d_690d,
            0x7e_4a00, 0xa7_2518,
        ],
    ),
    Design::new(
        "catppuccin-dark",
        "Catppuccin",
        true,
        [
            0x11_111b, 0x1e_1e2e, 0xcd_d6f4, 0xa6_adc8, 0x45_475a, 0xcb_a6f7, 0x26_2637, 0x6c_cb5f,
            0xfc_e100, 0xff_99a4,
        ],
    ),
    Design::new(
        "tokyo-night-light",
        "Tokyo Night",
        false,
        [
            0xd6_d8df, 0xe6_e7ed, 0x34_3b58, 0x4e_5579, 0xc1_c2c7, 0x29_59aa, 0xe1_e2e8, 0x0c_620c,
            0x76_4600, 0x9d_2216,
        ],
    ),
    Design::new(
        "tokyo-night-dark",
        "Tokyo Night",
        true,
        [
            0x16_161e, 0x1a_1b26, 0xa9_b1d6, 0x82_89ae, 0x36_3b54, 0x7a_a2f7, 0x1e_202e, 0x6c_cb5f,
            0xfc_e100, 0xff_99a4,
        ],
    ),
    Design::new(
        "everforest-light",
        "Everforest",
        false,
        [
            0xef_ebd4, 0xfd_f6e3, 0x5c_6a72, 0x5b_686f, 0xe0_dcc7, 0x8d_a101, 0xf4_f0d9, 0x0e_6f0e,
            0x8d_5400, 0xb0_2719,
        ],
    ),
    Design::new(
        "everforest-dark",
        "Everforest",
        true,
        [
            0x23_2a2e, 0x2d_353b, 0xd3_c6aa, 0xa0_aca3, 0x47_5258, 0xa7_c080, 0x34_3f44, 0x6c_cb5f,
            0xfc_e100, 0xff_99a4,
        ],
    ),
    Design::new(
        "rose-pine-light",
        "Rosé Pine",
        false,
        [
            0xf2_e9e1, 0xfa_f4ed, 0x46_4261, 0x66_637b, 0xdf_dad9, 0xd7_827e, 0xf4_ede8, 0x0e_6f0e,
            0x8d_5400, 0xb0_2719,
        ],
    ),
    Design::new(
        "rose-pine-dark",
        "Rosé Pine",
        true,
        [
            0x16_141f, 0x19_1724, 0xe0_def4, 0x90_8caa, 0x40_3d52, 0xeb_bcba, 0x21_202e, 0x6c_cb5f,
            0xfc_e100, 0xff_99a4,
        ],
    ),
    Design::new(
        "kanagawa-light",
        "Kanagawa",
        false,
        [
            0xdc_d5ac, 0xf2_ecbc, 0x54_5464, 0x5d_5b51, 0xd5_cea3, 0x4d_699b, 0xe5_ddb0, 0x0b_5c0b,
            0x76_4600, 0x9d_2216,
        ],
    ),
    Design::new(
        "kanagawa-dark",
        "Kanagawa",
        true,
        [
            0x18_1820, 0x1f_1f28, 0xdc_d7ba, 0xc8_c093, 0x36_3646, 0x7e_9cd8, 0x2d_4f67, 0x6c_cb5f,
            0xfc_e100, 0xff_99a4,
        ],
    ),
    Design::new(
        "ayu-light",
        "Ayu",
        false,
        [
            0xeb_eef0, 0xfc_fcfc, 0x5c_6166, 0x60_6874, 0xea_edef, 0xf2_9718, 0xf0_f1f3, 0x0e_6f0e,
            0x8d_5400, 0xba_291b,
        ],
    ),
    Design::new(
        "ayu-dark",
        "Ayu",
        true,
        [
            0x0d_1017, 0x10_141c, 0xbf_bdb6, 0x7c_8393, 0x1b_1f29, 0xe6_b450, 0x16_1a24, 0x6c_cb5f,
            0xfc_e100, 0xff_99a4,
        ],
    ),
    Design::new(
        "slate-light",
        "Slate",
        false,
        [
            0xe3_e7ec, 0xfa_fbfc, 0x20_272f, 0x43_4e5c, 0xc3_cad4, 0x0f_4191, 0x96_c1fc, 0x0d_690d,
            0x85_4f00, 0xb0_2719,
        ],
    ),
    Design::new(
        "slate-dark",
        "Slate",
        true,
        [
            0x1f_242a, 0x2b_323b, 0xe9_edf2, 0xca_d2dd, 0x4d_5866, 0xb2_d2ff, 0x16_50b0, 0x6c_cb5f,
            0xfc_e100, 0xff_99a4,
        ],
    ),
    Design::new(
        "midnight-light",
        "Midnight",
        false,
        [
            0xf7_f9ff, 0xe2_e8fc, 0x2c_3a72, 0x46_5591, 0xcb_d5f5, 0x13_5d5c, 0xc9_dade, 0x01_6630,
            0x97_3c00, 0xae_2c27,
        ],
    ),
    Design::new(
        "midnight-dark",
        "Midnight",
        true,
        [
            0x0c_1231, 0x18_224c, 0xd0_d7f2, 0x98_a4d3, 0x2c_3a72, 0x20_ded4, 0x10_3b52, 0x05_df72,
            0xff_b900, 0xfa_746d,
        ],
    ),
    Design::new(
        "oled-light",
        "OLED",
        false,
        [
            0xff_ffff, 0xf0_f0f0, 0x30_3030, 0x56_5656, 0xde_dede, 0x13_5d5c, 0xd0_dfde, 0x01_6630,
            0x97_3c00, 0xae_2c27,
        ],
    ),
    Design::new(
        "oled-dark",
        "OLED",
        true,
        [
            0x00_0000, 0x18_1818, 0xde_dede, 0xa6_a6a6, 0x30_3030, 0x20_ded4, 0x08_3835, 0x05_df72,
            0xff_b900, 0xfa_746d,
        ],
    ),
    Design::new(
        "sand-light",
        "Sand",
        false,
        [
            0xfc_f8ef, 0xf1_e7d3, 0x46_3823, 0x5b_4a32, 0xe2_d3b6, 0x13_5d5c, 0xcd_d9d2, 0x01_6630,
            0x97_3c00, 0xae_2c27,
        ],
    ),
    Design::new(
        "sand-dark",
        "Sand",
        true,
        [
            0x22_1a11, 0x2c_2318, 0xe2_d3b6, 0xb8_a27c, 0x48_392a, 0x20_ded4, 0x22_4138, 0x05_df72,
            0xff_b900, 0xfa_746d,
        ],
    ),
];
