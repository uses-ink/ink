use crate::names::names;
use unspliced::css::Color;

names! {
    /// The colours `xcolor` calls by the names of dvips.
    static DVIPS: u32 = {
    "Apricot" => 0x00fb_b982, "Aquamarine" => 0x0000_b5be, "Bittersweet" => 0x00c0_4f17, "Black" => 0x0022_1e1f,
    "Blue" => 0x002d_2f92, "BlueGreen" => 0x0000_b3b8, "BlueViolet" => 0x0047_3992, "BrickRed" => 0x00b6_321c,
    "Brown" => 0x0079_2500, "BurntOrange" => 0x00f7_921d, "CadetBlue" => 0x0074_729a, "CarnationPink" => 0x00f2_82b4,
    "Cerulean" => 0x0000_a2e3, "CornflowerBlue" => 0x0041_b0e4, "Cyan" => 0x0000_aeef, "Dandelion" => 0x00fd_bc42,
    "DarkOrchid" => 0x00a4_538a, "Emerald" => 0x0000_a99d, "ForestGreen" => 0x0000_9b55, "Fuchsia" => 0x008c_368c,
    "Goldenrod" => 0x00ff_df42, "Gray" => 0x0094_9698, "Green" => 0x0000_a64f, "GreenYellow" => 0x00df_e674,
    "JungleGreen" => 0x0000_a99a, "Lavender" => 0x00f4_9ec4, "LimeGreen" => 0x008d_c73e, "Magenta" => 0x00ec_008c,
    "Mahogany" => 0x00a9_341f, "Maroon" => 0x00af_3235, "Melon" => 0x00f8_9e7b, "MidnightBlue" => 0x0000_6795,
    "Mulberry" => 0x00a9_3c93, "NavyBlue" => 0x0000_6eb8, "OliveGreen" => 0x003c_8031, "Orange" => 0x00f5_8137,
    "OrangeRed" => 0x00ed_135a, "Orchid" => 0x00af_72b0, "Peach" => 0x00f7_965a, "Periwinkle" => 0x0079_77b8,
    "PineGreen" => 0x0000_8b72, "Plum" => 0x0092_268f, "ProcessBlue" => 0x0000_b0f0, "Purple" => 0x0099_479b,
    "RawSienna" => 0x0097_4006, "Red" => 0x00ed_1b23, "RedOrange" => 0x00f2_6035, "RedViolet" => 0x00a1_246b,
    "Rhodamine" => 0x00ef_559f, "RoyalBlue" => 0x0000_71bc, "RoyalPurple" => 0x0061_3f99, "RubineRed" => 0x00ed_017d,
    "Salmon" => 0x00f6_9289, "SeaGreen" => 0x003f_bc9d, "Sepia" => 0x0067_1800, "SkyBlue" => 0x0046_c5dd,
    "SpringGreen" => 0x00c6_dc67, "Tan" => 0x00da_9d76, "TealBlue" => 0x0000_aeb3, "Thistle" => 0x00d8_83b7,
    "Turquoise" => 0x0000_b4ce, "Violet" => 0x0058_429b, "VioletRed" => 0x00ef_58a0, "White" => 0x00ff_ffff,
    "WildStrawberry" => 0x00ee_2967, "Yellow" => 0x00ff_f200, "YellowGreen" => 0x0098_cc70, "YellowOrange" => 0x00fa_a21a,
    }
}

names! {
    /// The colours CSS calls by a name, whatever its case.
    static CSS: u32 = {
    "aliceblue" => 0x00f0_f8ff, "antiquewhite" => 0x00fa_ebd7, "aqua" => 0x0000_ffff, "cyan" => 0x0000_ffff,
    "aquamarine" => 0x007f_ffd4, "azure" => 0x00f0_ffff, "beige" => 0x00f5_f5dc, "bisque" => 0x00ff_e4c4, "black" => 0x0000_0000,
    "blanchedalmond" => 0x00ff_ebcd, "blue" => 0x0000_00ff, "blueviolet" => 0x008a_2be2, "brown" => 0x00a5_2a2a,
    "burlywood" => 0x00de_b887, "cadetblue" => 0x005f_9ea0, "chartreuse" => 0x007f_ff00, "chocolate" => 0x00d2_691e,
    "coral" => 0x00ff_7f50, "cornflowerblue" => 0x0064_95ed, "cornsilk" => 0x00ff_f8dc, "crimson" => 0x00dc_143c,
    "darkblue" => 0x0000_008b, "darkcyan" => 0x0000_8b8b, "darkgoldenrod" => 0x00b8_860b, "darkgray" => 0x00a9_a9a9,
    "darkgreen" => 0x0000_6400, "darkgrey" => 0x00a9_a9a9, "darkkhaki" => 0x00bd_b76b, "darkmagenta" => 0x008b_008b,
    "darkolivegreen" => 0x0055_6b2f, "darkorange" => 0x00ff_8c00, "darkorchid" => 0x0099_32cc, "darkred" => 0x008b_0000,
    "darksalmon" => 0x00e9_967a, "darkseagreen" => 0x008f_bc8f, "darkslateblue" => 0x0048_3d8b, "darkslategray" => 0x002f_4f4f,
    "darkslategrey" => 0x002f_4f4f, "darkturquoise" => 0x0000_ced1, "darkviolet" => 0x0094_00d3, "deeppink" => 0x00ff_1493,
    "deepskyblue" => 0x0000_bfff, "dimgray" => 0x0069_6969, "dimgrey" => 0x0069_6969, "dodgerblue" => 0x001e_90ff,
    "firebrick" => 0x00b2_2222, "floralwhite" => 0x00ff_faf0, "forestgreen" => 0x0022_8b22, "magenta" => 0x00ff_00ff,
    "fuchsia" => 0x00ff_00ff, "gainsboro" => 0x00dc_dcdc, "ghostwhite" => 0x00f8_f8ff, "gold" => 0x00ff_d700,
    "goldenrod" => 0x00da_a520, "grey" => 0x0080_8080, "gray" => 0x0080_8080, "green" => 0x0000_8000, "greenyellow" => 0x00ad_ff2f,
    "honeydew" => 0x00f0_fff0, "hotpink" => 0x00ff_69b4, "indianred" => 0x00cd_5c5c, "indigo" => 0x004b_0082, "ivory" => 0x00ff_fff0,
    "khaki" => 0x00f0_e68c, "lavender" => 0x00e6_e6fa, "lavenderblush" => 0x00ff_f0f5, "lawngreen" => 0x007c_fc00,
    "lemonchiffon" => 0x00ff_facd, "lightblue" => 0x00ad_d8e6, "lightcoral" => 0x00f0_8080, "lightcyan" => 0x00e0_ffff,
    "lightgoldenrodyellow" => 0x00fa_fad2, "lightgray" => 0x00d3_d3d3, "lightgreen" => 0x0090_ee90, "lightgrey" => 0x00d3_d3d3,
    "lightpink" => 0x00ff_b6c1, "lightsalmon" => 0x00ff_a07a, "lightseagreen" => 0x0020_b2aa, "lightskyblue" => 0x0087_cefa,
    "lightslategray" => 0x0077_8899, "lightslategrey" => 0x0077_8899, "lightsteelblue" => 0x00b0_c4de,
    "lightyellow" => 0x00ff_ffe0, "lime" => 0x0000_ff00, "limegreen" => 0x0032_cd32, "linen" => 0x00fa_f0e6, "maroon" => 0x0080_0000,
    "mediumaquamarine" => 0x0066_cdaa, "mediumblue" => 0x0000_00cd, "mediumorchid" => 0x00ba_55d3, "mediumpurple" => 0x0093_70db,
    "mediumseagreen" => 0x003c_b371, "mediumslateblue" => 0x007b_68ee, "mediumspringgreen" => 0x0000_fa9a,
    "mediumturquoise" => 0x0048_d1cc, "mediumvioletred" => 0x00c7_1585, "midnightblue" => 0x0019_1970, "mintcream" => 0x00f5_fffa,
    "mistyrose" => 0x00ff_e4e1, "moccasin" => 0x00ff_e4b5, "navajowhite" => 0x00ff_dead, "navy" => 0x0000_0080,
    "oldlace" => 0x00fd_f5e6, "olive" => 0x0080_8000, "olivedrab" => 0x006b_8e23, "orange" => 0x00ff_a500,
    "orangered" => 0x00ff_4500, "orchid" => 0x00da_70d6, "palegoldenrod" => 0x00ee_e8aa, "palegreen" => 0x0098_fb98,
    "paleturquoise" => 0x00af_eeee, "palevioletred" => 0x00db_7093, "papayawhip" => 0x00ff_efd5, "peachpuff" => 0x00ff_dab9,
    "peru" => 0x00cd_853f, "pink" => 0x00ff_c0cb, "plum" => 0x00dd_a0dd, "powderblue" => 0x00b0_e0e6, "purple" => 0x0080_0080,
    "rebeccapurple" => 0x0066_3399, "red" => 0x00ff_0000, "rosybrown" => 0x00bc_8f8f, "royalblue" => 0x0041_69e1,
    "saddlebrown" => 0x008b_4513, "salmon" => 0x00fa_8072, "sandybrown" => 0x00f4_a460, "seagreen" => 0x002e_8b57,
    "seashell" => 0x00ff_f5ee, "sienna" => 0x00a0_522d, "silver" => 0x00c0_c0c0, "skyblue" => 0x0087_ceeb,
    "slateblue" => 0x006a_5acd, "slategray" => 0x0070_8090, "slategrey" => 0x0070_8090, "snow" => 0x00ff_fafa,
    "springgreen" => 0x0000_ff7f, "steelblue" => 0x0046_82b4, "tan" => 0x00d2_b48c, "teal" => 0x0000_8080, "thistle" => 0x00d8_bfd8,
    "tomato" => 0x00ff_6347, "turquoise" => 0x0040_e0d0, "violet" => 0x00ee_82ee, "wheat" => 0x00f5_deb3, "white" => 0x00ff_ffff,
    "whitesmoke" => 0x00f5_f5f5, "yellow" => 0x00ff_ff00, "yellowgreen" => 0x009a_cd32,
    }
}

/// The colour of a name, those of dvips first, or of `#` and six digits.
pub fn named(name: &str) -> Option<Color> {
    let name = name.trim();
    let named = DVIPS.get(name).or_else(|| CSS.get(&name.to_ascii_lowercase()));
    named.map(Color::hex).or_else(|| Color::checked(name).ok())
}
