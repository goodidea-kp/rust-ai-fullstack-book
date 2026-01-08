use super::*;
impl std::fmt::Display for Iso3166CountryCode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match *self {
            Iso3166CountryCode::Ad => write!(f, "AD"),
            Iso3166CountryCode::Ae => write!(f, "AE"),
            Iso3166CountryCode::Af => write!(f, "AF"),
            Iso3166CountryCode::Ag => write!(f, "AG"),
            Iso3166CountryCode::Ai => write!(f, "AI"),
            Iso3166CountryCode::Al => write!(f, "AL"),
            Iso3166CountryCode::Am => write!(f, "AM"),
            Iso3166CountryCode::Ao => write!(f, "AO"),
            Iso3166CountryCode::Aq => write!(f, "AQ"),
            Iso3166CountryCode::Ar => write!(f, "AR"),
            Iso3166CountryCode::As => write!(f, "AS"),
            Iso3166CountryCode::At => write!(f, "AT"),
            Iso3166CountryCode::Au => write!(f, "AU"),
            Iso3166CountryCode::Aw => write!(f, "AW"),
            Iso3166CountryCode::Ax => write!(f, "AX"),
            Iso3166CountryCode::Az => write!(f, "AZ"),
            Iso3166CountryCode::Ba => write!(f, "BA"),
            Iso3166CountryCode::Bb => write!(f, "BB"),
            Iso3166CountryCode::Bd => write!(f, "BD"),
            Iso3166CountryCode::Be => write!(f, "BE"),
            Iso3166CountryCode::Bf => write!(f, "BF"),
            Iso3166CountryCode::Bg => write!(f, "BG"),
            Iso3166CountryCode::Bh => write!(f, "BH"),
            Iso3166CountryCode::Bi => write!(f, "BI"),
            Iso3166CountryCode::Bj => write!(f, "BJ"),
            Iso3166CountryCode::Bl => write!(f, "BL"),
            Iso3166CountryCode::Bm => write!(f, "BM"),
            Iso3166CountryCode::Bn => write!(f, "BN"),
            Iso3166CountryCode::Bo => write!(f, "BO"),
            Iso3166CountryCode::Bq => write!(f, "BQ"),
            Iso3166CountryCode::Br => write!(f, "BR"),
            Iso3166CountryCode::Bs => write!(f, "BS"),
            Iso3166CountryCode::Bt => write!(f, "BT"),
            Iso3166CountryCode::Bv => write!(f, "BV"),
            Iso3166CountryCode::Bw => write!(f, "BW"),
            Iso3166CountryCode::By => write!(f, "BY"),
            Iso3166CountryCode::Bz => write!(f, "BZ"),
            Iso3166CountryCode::Ca => write!(f, "CA"),
            Iso3166CountryCode::Cc => write!(f, "CC"),
            Iso3166CountryCode::Cd => write!(f, "CD"),
            Iso3166CountryCode::Cf => write!(f, "CF"),
            Iso3166CountryCode::Cg => write!(f, "CG"),
            Iso3166CountryCode::Ch => write!(f, "CH"),
            Iso3166CountryCode::Ci => write!(f, "CI"),
            Iso3166CountryCode::Ck => write!(f, "CK"),
            Iso3166CountryCode::Cl => write!(f, "CL"),
            Iso3166CountryCode::Cm => write!(f, "CM"),
            Iso3166CountryCode::Cn => write!(f, "CN"),
            Iso3166CountryCode::Co => write!(f, "CO"),
            Iso3166CountryCode::Cr => write!(f, "CR"),
            Iso3166CountryCode::Cu => write!(f, "CU"),
            Iso3166CountryCode::Cv => write!(f, "CV"),
            Iso3166CountryCode::Cw => write!(f, "CW"),
            Iso3166CountryCode::Cx => write!(f, "CX"),
            Iso3166CountryCode::Cy => write!(f, "CY"),
            Iso3166CountryCode::Cz => write!(f, "CZ"),
            Iso3166CountryCode::De => write!(f, "DE"),
            Iso3166CountryCode::Dj => write!(f, "DJ"),
            Iso3166CountryCode::Dk => write!(f, "DK"),
            Iso3166CountryCode::Dm => write!(f, "DM"),
            Iso3166CountryCode::Do => write!(f, "DO"),
            Iso3166CountryCode::Dz => write!(f, "DZ"),
            Iso3166CountryCode::Ec => write!(f, "EC"),
            Iso3166CountryCode::Ee => write!(f, "EE"),
            Iso3166CountryCode::Eg => write!(f, "EG"),
            Iso3166CountryCode::Eh => write!(f, "EH"),
            Iso3166CountryCode::Er => write!(f, "ER"),
            Iso3166CountryCode::Es => write!(f, "ES"),
            Iso3166CountryCode::Et => write!(f, "ET"),
            Iso3166CountryCode::Fi => write!(f, "FI"),
            Iso3166CountryCode::Fj => write!(f, "FJ"),
            Iso3166CountryCode::Fk => write!(f, "FK"),
            Iso3166CountryCode::Fm => write!(f, "FM"),
            Iso3166CountryCode::Fo => write!(f, "FO"),
            Iso3166CountryCode::Fr => write!(f, "FR"),
            Iso3166CountryCode::Ga => write!(f, "GA"),
            Iso3166CountryCode::Gb => write!(f, "GB"),
            Iso3166CountryCode::Gd => write!(f, "GD"),
            Iso3166CountryCode::Ge => write!(f, "GE"),
            Iso3166CountryCode::Gf => write!(f, "GF"),
            Iso3166CountryCode::Gg => write!(f, "GG"),
            Iso3166CountryCode::Gh => write!(f, "GH"),
            Iso3166CountryCode::Gi => write!(f, "GI"),
            Iso3166CountryCode::Gl => write!(f, "GL"),
            Iso3166CountryCode::Gm => write!(f, "GM"),
            Iso3166CountryCode::Gn => write!(f, "GN"),
            Iso3166CountryCode::Gp => write!(f, "GP"),
            Iso3166CountryCode::Gq => write!(f, "GQ"),
            Iso3166CountryCode::Gr => write!(f, "GR"),
            Iso3166CountryCode::Gs => write!(f, "GS"),
            Iso3166CountryCode::Gt => write!(f, "GT"),
            Iso3166CountryCode::Gu => write!(f, "GU"),
            Iso3166CountryCode::Gw => write!(f, "GW"),
            Iso3166CountryCode::Gy => write!(f, "GY"),
            Iso3166CountryCode::Hk => write!(f, "HK"),
            Iso3166CountryCode::Hm => write!(f, "HM"),
            Iso3166CountryCode::Hn => write!(f, "HN"),
            Iso3166CountryCode::Hr => write!(f, "HR"),
            Iso3166CountryCode::Ht => write!(f, "HT"),
            Iso3166CountryCode::Hu => write!(f, "HU"),
            Iso3166CountryCode::Id => write!(f, "ID"),
            Iso3166CountryCode::Ie => write!(f, "IE"),
            Iso3166CountryCode::Il => write!(f, "IL"),
            Iso3166CountryCode::Im => write!(f, "IM"),
            Iso3166CountryCode::In => write!(f, "IN"),
            Iso3166CountryCode::Io => write!(f, "IO"),
            Iso3166CountryCode::Iq => write!(f, "IQ"),
            Iso3166CountryCode::Ir => write!(f, "IR"),
            Iso3166CountryCode::Is => write!(f, "IS"),
            Iso3166CountryCode::It => write!(f, "IT"),
            Iso3166CountryCode::Je => write!(f, "JE"),
            Iso3166CountryCode::Jm => write!(f, "JM"),
            Iso3166CountryCode::Jo => write!(f, "JO"),
            Iso3166CountryCode::Jp => write!(f, "JP"),
            Iso3166CountryCode::Ke => write!(f, "KE"),
            Iso3166CountryCode::Kg => write!(f, "KG"),
            Iso3166CountryCode::Kh => write!(f, "KH"),
            Iso3166CountryCode::Ki => write!(f, "KI"),
            Iso3166CountryCode::Km => write!(f, "KM"),
            Iso3166CountryCode::Kn => write!(f, "KN"),
            Iso3166CountryCode::Kp => write!(f, "KP"),
            Iso3166CountryCode::Kr => write!(f, "KR"),
            Iso3166CountryCode::Kw => write!(f, "KW"),
            Iso3166CountryCode::Ky => write!(f, "KY"),
            Iso3166CountryCode::Kz => write!(f, "KZ"),
            Iso3166CountryCode::La => write!(f, "LA"),
            Iso3166CountryCode::Lb => write!(f, "LB"),
            Iso3166CountryCode::Lc => write!(f, "LC"),
            Iso3166CountryCode::Li => write!(f, "LI"),
            Iso3166CountryCode::Lk => write!(f, "LK"),
            Iso3166CountryCode::Lr => write!(f, "LR"),
            Iso3166CountryCode::Ls => write!(f, "LS"),
            Iso3166CountryCode::Lt => write!(f, "LT"),
            Iso3166CountryCode::Lu => write!(f, "LU"),
            Iso3166CountryCode::Lv => write!(f, "LV"),
            Iso3166CountryCode::Ly => write!(f, "LY"),
            Iso3166CountryCode::Ma => write!(f, "MA"),
            Iso3166CountryCode::Mc => write!(f, "MC"),
            Iso3166CountryCode::Md => write!(f, "MD"),
            Iso3166CountryCode::Me => write!(f, "ME"),
            Iso3166CountryCode::Mf => write!(f, "MF"),
            Iso3166CountryCode::Mg => write!(f, "MG"),
            Iso3166CountryCode::Mh => write!(f, "MH"),
            Iso3166CountryCode::Mk => write!(f, "MK"),
            Iso3166CountryCode::Ml => write!(f, "ML"),
            Iso3166CountryCode::Mm => write!(f, "MM"),
            Iso3166CountryCode::Mn => write!(f, "MN"),
            Iso3166CountryCode::Mo => write!(f, "MO"),
            Iso3166CountryCode::Mp => write!(f, "MP"),
            Iso3166CountryCode::Mq => write!(f, "MQ"),
            Iso3166CountryCode::Mr => write!(f, "MR"),
            Iso3166CountryCode::Ms => write!(f, "MS"),
            Iso3166CountryCode::Mt => write!(f, "MT"),
            Iso3166CountryCode::Mu => write!(f, "MU"),
            Iso3166CountryCode::Mv => write!(f, "MV"),
            Iso3166CountryCode::Mw => write!(f, "MW"),
            Iso3166CountryCode::Mx => write!(f, "MX"),
            Iso3166CountryCode::My => write!(f, "MY"),
            Iso3166CountryCode::Mz => write!(f, "MZ"),
            Iso3166CountryCode::Na => write!(f, "NA"),
            Iso3166CountryCode::Nc => write!(f, "NC"),
            Iso3166CountryCode::Ne => write!(f, "NE"),
            Iso3166CountryCode::Nf => write!(f, "NF"),
            Iso3166CountryCode::Ng => write!(f, "NG"),
            Iso3166CountryCode::Ni => write!(f, "NI"),
            Iso3166CountryCode::Nl => write!(f, "NL"),
            Iso3166CountryCode::No => write!(f, "NO"),
            Iso3166CountryCode::Np => write!(f, "NP"),
            Iso3166CountryCode::Nr => write!(f, "NR"),
            Iso3166CountryCode::Nu => write!(f, "NU"),
            Iso3166CountryCode::Nz => write!(f, "NZ"),
            Iso3166CountryCode::Om => write!(f, "OM"),
            Iso3166CountryCode::Pa => write!(f, "PA"),
            Iso3166CountryCode::Pe => write!(f, "PE"),
            Iso3166CountryCode::Pf => write!(f, "PF"),
            Iso3166CountryCode::Pg => write!(f, "PG"),
            Iso3166CountryCode::Ph => write!(f, "PH"),
            Iso3166CountryCode::Pk => write!(f, "PK"),
            Iso3166CountryCode::Pl => write!(f, "PL"),
            Iso3166CountryCode::Pm => write!(f, "PM"),
            Iso3166CountryCode::Pn => write!(f, "PN"),
            Iso3166CountryCode::Pr => write!(f, "PR"),
            Iso3166CountryCode::Ps => write!(f, "PS"),
            Iso3166CountryCode::Pt => write!(f, "PT"),
            Iso3166CountryCode::Pw => write!(f, "PW"),
            Iso3166CountryCode::Py => write!(f, "PY"),
            Iso3166CountryCode::Qa => write!(f, "QA"),
            Iso3166CountryCode::Re => write!(f, "RE"),
            Iso3166CountryCode::Ro => write!(f, "RO"),
            Iso3166CountryCode::Rs => write!(f, "RS"),
            Iso3166CountryCode::Ru => write!(f, "RU"),
            Iso3166CountryCode::Rw => write!(f, "RW"),
            Iso3166CountryCode::Sa => write!(f, "SA"),
            Iso3166CountryCode::Sb => write!(f, "SB"),
            Iso3166CountryCode::Sc => write!(f, "SC"),
            Iso3166CountryCode::Sd => write!(f, "SD"),
            Iso3166CountryCode::Se => write!(f, "SE"),
            Iso3166CountryCode::Sg => write!(f, "SG"),
            Iso3166CountryCode::Sh => write!(f, "SH"),
            Iso3166CountryCode::Si => write!(f, "SI"),
            Iso3166CountryCode::Sj => write!(f, "SJ"),
            Iso3166CountryCode::Sk => write!(f, "SK"),
            Iso3166CountryCode::Sl => write!(f, "SL"),
            Iso3166CountryCode::Sm => write!(f, "SM"),
            Iso3166CountryCode::Sn => write!(f, "SN"),
            Iso3166CountryCode::So => write!(f, "SO"),
            Iso3166CountryCode::Sr => write!(f, "SR"),
            Iso3166CountryCode::Ss => write!(f, "SS"),
            Iso3166CountryCode::St => write!(f, "ST"),
            Iso3166CountryCode::Sv => write!(f, "SV"),
            Iso3166CountryCode::Sx => write!(f, "SX"),
            Iso3166CountryCode::Sy => write!(f, "SY"),
            Iso3166CountryCode::Sz => write!(f, "SZ"),
            Iso3166CountryCode::Tc => write!(f, "TC"),
            Iso3166CountryCode::Td => write!(f, "TD"),
            Iso3166CountryCode::Tf => write!(f, "TF"),
            Iso3166CountryCode::Tg => write!(f, "TG"),
            Iso3166CountryCode::Th => write!(f, "TH"),
            Iso3166CountryCode::Tj => write!(f, "TJ"),
            Iso3166CountryCode::Tk => write!(f, "TK"),
            Iso3166CountryCode::Tl => write!(f, "TL"),
            Iso3166CountryCode::Tm => write!(f, "TM"),
            Iso3166CountryCode::Tn => write!(f, "TN"),
            Iso3166CountryCode::To => write!(f, "TO"),
            Iso3166CountryCode::Tr => write!(f, "TR"),
            Iso3166CountryCode::Tt => write!(f, "TT"),
            Iso3166CountryCode::Tv => write!(f, "TV"),
            Iso3166CountryCode::Tw => write!(f, "TW"),
            Iso3166CountryCode::Tz => write!(f, "TZ"),
            Iso3166CountryCode::Ua => write!(f, "UA"),
            Iso3166CountryCode::Ug => write!(f, "UG"),
            Iso3166CountryCode::Um => write!(f, "UM"),
            Iso3166CountryCode::Us => write!(f, "US"),
            Iso3166CountryCode::Uy => write!(f, "UY"),
            Iso3166CountryCode::Uz => write!(f, "UZ"),
            Iso3166CountryCode::Va => write!(f, "VA"),
            Iso3166CountryCode::Vc => write!(f, "VC"),
            Iso3166CountryCode::Ve => write!(f, "VE"),
            Iso3166CountryCode::Vg => write!(f, "VG"),
            Iso3166CountryCode::Vi => write!(f, "VI"),
            Iso3166CountryCode::Vn => write!(f, "VN"),
            Iso3166CountryCode::Vu => write!(f, "VU"),
            Iso3166CountryCode::Wf => write!(f, "WF"),
            Iso3166CountryCode::Ws => write!(f, "WS"),
            Iso3166CountryCode::Ye => write!(f, "YE"),
            Iso3166CountryCode::Yt => write!(f, "YT"),
            Iso3166CountryCode::Za => write!(f, "ZA"),
            Iso3166CountryCode::Zm => write!(f, "ZM"),
            Iso3166CountryCode::Zw => write!(f, "ZW"),
        }
    }
}
impl std::str::FromStr for Iso3166CountryCode {
    type Err = String;
    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        match s {
            "AD" => std::result::Result::Ok(Iso3166CountryCode::Ad),
            "AE" => std::result::Result::Ok(Iso3166CountryCode::Ae),
            "AF" => std::result::Result::Ok(Iso3166CountryCode::Af),
            "AG" => std::result::Result::Ok(Iso3166CountryCode::Ag),
            "AI" => std::result::Result::Ok(Iso3166CountryCode::Ai),
            "AL" => std::result::Result::Ok(Iso3166CountryCode::Al),
            "AM" => std::result::Result::Ok(Iso3166CountryCode::Am),
            "AO" => std::result::Result::Ok(Iso3166CountryCode::Ao),
            "AQ" => std::result::Result::Ok(Iso3166CountryCode::Aq),
            "AR" => std::result::Result::Ok(Iso3166CountryCode::Ar),
            "AS" => std::result::Result::Ok(Iso3166CountryCode::As),
            "AT" => std::result::Result::Ok(Iso3166CountryCode::At),
            "AU" => std::result::Result::Ok(Iso3166CountryCode::Au),
            "AW" => std::result::Result::Ok(Iso3166CountryCode::Aw),
            "AX" => std::result::Result::Ok(Iso3166CountryCode::Ax),
            "AZ" => std::result::Result::Ok(Iso3166CountryCode::Az),
            "BA" => std::result::Result::Ok(Iso3166CountryCode::Ba),
            "BB" => std::result::Result::Ok(Iso3166CountryCode::Bb),
            "BD" => std::result::Result::Ok(Iso3166CountryCode::Bd),
            "BE" => std::result::Result::Ok(Iso3166CountryCode::Be),
            "BF" => std::result::Result::Ok(Iso3166CountryCode::Bf),
            "BG" => std::result::Result::Ok(Iso3166CountryCode::Bg),
            "BH" => std::result::Result::Ok(Iso3166CountryCode::Bh),
            "BI" => std::result::Result::Ok(Iso3166CountryCode::Bi),
            "BJ" => std::result::Result::Ok(Iso3166CountryCode::Bj),
            "BL" => std::result::Result::Ok(Iso3166CountryCode::Bl),
            "BM" => std::result::Result::Ok(Iso3166CountryCode::Bm),
            "BN" => std::result::Result::Ok(Iso3166CountryCode::Bn),
            "BO" => std::result::Result::Ok(Iso3166CountryCode::Bo),
            "BQ" => std::result::Result::Ok(Iso3166CountryCode::Bq),
            "BR" => std::result::Result::Ok(Iso3166CountryCode::Br),
            "BS" => std::result::Result::Ok(Iso3166CountryCode::Bs),
            "BT" => std::result::Result::Ok(Iso3166CountryCode::Bt),
            "BV" => std::result::Result::Ok(Iso3166CountryCode::Bv),
            "BW" => std::result::Result::Ok(Iso3166CountryCode::Bw),
            "BY" => std::result::Result::Ok(Iso3166CountryCode::By),
            "BZ" => std::result::Result::Ok(Iso3166CountryCode::Bz),
            "CA" => std::result::Result::Ok(Iso3166CountryCode::Ca),
            "CC" => std::result::Result::Ok(Iso3166CountryCode::Cc),
            "CD" => std::result::Result::Ok(Iso3166CountryCode::Cd),
            "CF" => std::result::Result::Ok(Iso3166CountryCode::Cf),
            "CG" => std::result::Result::Ok(Iso3166CountryCode::Cg),
            "CH" => std::result::Result::Ok(Iso3166CountryCode::Ch),
            "CI" => std::result::Result::Ok(Iso3166CountryCode::Ci),
            "CK" => std::result::Result::Ok(Iso3166CountryCode::Ck),
            "CL" => std::result::Result::Ok(Iso3166CountryCode::Cl),
            "CM" => std::result::Result::Ok(Iso3166CountryCode::Cm),
            "CN" => std::result::Result::Ok(Iso3166CountryCode::Cn),
            "CO" => std::result::Result::Ok(Iso3166CountryCode::Co),
            "CR" => std::result::Result::Ok(Iso3166CountryCode::Cr),
            "CU" => std::result::Result::Ok(Iso3166CountryCode::Cu),
            "CV" => std::result::Result::Ok(Iso3166CountryCode::Cv),
            "CW" => std::result::Result::Ok(Iso3166CountryCode::Cw),
            "CX" => std::result::Result::Ok(Iso3166CountryCode::Cx),
            "CY" => std::result::Result::Ok(Iso3166CountryCode::Cy),
            "CZ" => std::result::Result::Ok(Iso3166CountryCode::Cz),
            "DE" => std::result::Result::Ok(Iso3166CountryCode::De),
            "DJ" => std::result::Result::Ok(Iso3166CountryCode::Dj),
            "DK" => std::result::Result::Ok(Iso3166CountryCode::Dk),
            "DM" => std::result::Result::Ok(Iso3166CountryCode::Dm),
            "DO" => std::result::Result::Ok(Iso3166CountryCode::Do),
            "DZ" => std::result::Result::Ok(Iso3166CountryCode::Dz),
            "EC" => std::result::Result::Ok(Iso3166CountryCode::Ec),
            "EE" => std::result::Result::Ok(Iso3166CountryCode::Ee),
            "EG" => std::result::Result::Ok(Iso3166CountryCode::Eg),
            "EH" => std::result::Result::Ok(Iso3166CountryCode::Eh),
            "ER" => std::result::Result::Ok(Iso3166CountryCode::Er),
            "ES" => std::result::Result::Ok(Iso3166CountryCode::Es),
            "ET" => std::result::Result::Ok(Iso3166CountryCode::Et),
            "FI" => std::result::Result::Ok(Iso3166CountryCode::Fi),
            "FJ" => std::result::Result::Ok(Iso3166CountryCode::Fj),
            "FK" => std::result::Result::Ok(Iso3166CountryCode::Fk),
            "FM" => std::result::Result::Ok(Iso3166CountryCode::Fm),
            "FO" => std::result::Result::Ok(Iso3166CountryCode::Fo),
            "FR" => std::result::Result::Ok(Iso3166CountryCode::Fr),
            "GA" => std::result::Result::Ok(Iso3166CountryCode::Ga),
            "GB" => std::result::Result::Ok(Iso3166CountryCode::Gb),
            "GD" => std::result::Result::Ok(Iso3166CountryCode::Gd),
            "GE" => std::result::Result::Ok(Iso3166CountryCode::Ge),
            "GF" => std::result::Result::Ok(Iso3166CountryCode::Gf),
            "GG" => std::result::Result::Ok(Iso3166CountryCode::Gg),
            "GH" => std::result::Result::Ok(Iso3166CountryCode::Gh),
            "GI" => std::result::Result::Ok(Iso3166CountryCode::Gi),
            "GL" => std::result::Result::Ok(Iso3166CountryCode::Gl),
            "GM" => std::result::Result::Ok(Iso3166CountryCode::Gm),
            "GN" => std::result::Result::Ok(Iso3166CountryCode::Gn),
            "GP" => std::result::Result::Ok(Iso3166CountryCode::Gp),
            "GQ" => std::result::Result::Ok(Iso3166CountryCode::Gq),
            "GR" => std::result::Result::Ok(Iso3166CountryCode::Gr),
            "GS" => std::result::Result::Ok(Iso3166CountryCode::Gs),
            "GT" => std::result::Result::Ok(Iso3166CountryCode::Gt),
            "GU" => std::result::Result::Ok(Iso3166CountryCode::Gu),
            "GW" => std::result::Result::Ok(Iso3166CountryCode::Gw),
            "GY" => std::result::Result::Ok(Iso3166CountryCode::Gy),
            "HK" => std::result::Result::Ok(Iso3166CountryCode::Hk),
            "HM" => std::result::Result::Ok(Iso3166CountryCode::Hm),
            "HN" => std::result::Result::Ok(Iso3166CountryCode::Hn),
            "HR" => std::result::Result::Ok(Iso3166CountryCode::Hr),
            "HT" => std::result::Result::Ok(Iso3166CountryCode::Ht),
            "HU" => std::result::Result::Ok(Iso3166CountryCode::Hu),
            "ID" => std::result::Result::Ok(Iso3166CountryCode::Id),
            "IE" => std::result::Result::Ok(Iso3166CountryCode::Ie),
            "IL" => std::result::Result::Ok(Iso3166CountryCode::Il),
            "IM" => std::result::Result::Ok(Iso3166CountryCode::Im),
            "IN" => std::result::Result::Ok(Iso3166CountryCode::In),
            "IO" => std::result::Result::Ok(Iso3166CountryCode::Io),
            "IQ" => std::result::Result::Ok(Iso3166CountryCode::Iq),
            "IR" => std::result::Result::Ok(Iso3166CountryCode::Ir),
            "IS" => std::result::Result::Ok(Iso3166CountryCode::Is),
            "IT" => std::result::Result::Ok(Iso3166CountryCode::It),
            "JE" => std::result::Result::Ok(Iso3166CountryCode::Je),
            "JM" => std::result::Result::Ok(Iso3166CountryCode::Jm),
            "JO" => std::result::Result::Ok(Iso3166CountryCode::Jo),
            "JP" => std::result::Result::Ok(Iso3166CountryCode::Jp),
            "KE" => std::result::Result::Ok(Iso3166CountryCode::Ke),
            "KG" => std::result::Result::Ok(Iso3166CountryCode::Kg),
            "KH" => std::result::Result::Ok(Iso3166CountryCode::Kh),
            "KI" => std::result::Result::Ok(Iso3166CountryCode::Ki),
            "KM" => std::result::Result::Ok(Iso3166CountryCode::Km),
            "KN" => std::result::Result::Ok(Iso3166CountryCode::Kn),
            "KP" => std::result::Result::Ok(Iso3166CountryCode::Kp),
            "KR" => std::result::Result::Ok(Iso3166CountryCode::Kr),
            "KW" => std::result::Result::Ok(Iso3166CountryCode::Kw),
            "KY" => std::result::Result::Ok(Iso3166CountryCode::Ky),
            "KZ" => std::result::Result::Ok(Iso3166CountryCode::Kz),
            "LA" => std::result::Result::Ok(Iso3166CountryCode::La),
            "LB" => std::result::Result::Ok(Iso3166CountryCode::Lb),
            "LC" => std::result::Result::Ok(Iso3166CountryCode::Lc),
            "LI" => std::result::Result::Ok(Iso3166CountryCode::Li),
            "LK" => std::result::Result::Ok(Iso3166CountryCode::Lk),
            "LR" => std::result::Result::Ok(Iso3166CountryCode::Lr),
            "LS" => std::result::Result::Ok(Iso3166CountryCode::Ls),
            "LT" => std::result::Result::Ok(Iso3166CountryCode::Lt),
            "LU" => std::result::Result::Ok(Iso3166CountryCode::Lu),
            "LV" => std::result::Result::Ok(Iso3166CountryCode::Lv),
            "LY" => std::result::Result::Ok(Iso3166CountryCode::Ly),
            "MA" => std::result::Result::Ok(Iso3166CountryCode::Ma),
            "MC" => std::result::Result::Ok(Iso3166CountryCode::Mc),
            "MD" => std::result::Result::Ok(Iso3166CountryCode::Md),
            "ME" => std::result::Result::Ok(Iso3166CountryCode::Me),
            "MF" => std::result::Result::Ok(Iso3166CountryCode::Mf),
            "MG" => std::result::Result::Ok(Iso3166CountryCode::Mg),
            "MH" => std::result::Result::Ok(Iso3166CountryCode::Mh),
            "MK" => std::result::Result::Ok(Iso3166CountryCode::Mk),
            "ML" => std::result::Result::Ok(Iso3166CountryCode::Ml),
            "MM" => std::result::Result::Ok(Iso3166CountryCode::Mm),
            "MN" => std::result::Result::Ok(Iso3166CountryCode::Mn),
            "MO" => std::result::Result::Ok(Iso3166CountryCode::Mo),
            "MP" => std::result::Result::Ok(Iso3166CountryCode::Mp),
            "MQ" => std::result::Result::Ok(Iso3166CountryCode::Mq),
            "MR" => std::result::Result::Ok(Iso3166CountryCode::Mr),
            "MS" => std::result::Result::Ok(Iso3166CountryCode::Ms),
            "MT" => std::result::Result::Ok(Iso3166CountryCode::Mt),
            "MU" => std::result::Result::Ok(Iso3166CountryCode::Mu),
            "MV" => std::result::Result::Ok(Iso3166CountryCode::Mv),
            "MW" => std::result::Result::Ok(Iso3166CountryCode::Mw),
            "MX" => std::result::Result::Ok(Iso3166CountryCode::Mx),
            "MY" => std::result::Result::Ok(Iso3166CountryCode::My),
            "MZ" => std::result::Result::Ok(Iso3166CountryCode::Mz),
            "NA" => std::result::Result::Ok(Iso3166CountryCode::Na),
            "NC" => std::result::Result::Ok(Iso3166CountryCode::Nc),
            "NE" => std::result::Result::Ok(Iso3166CountryCode::Ne),
            "NF" => std::result::Result::Ok(Iso3166CountryCode::Nf),
            "NG" => std::result::Result::Ok(Iso3166CountryCode::Ng),
            "NI" => std::result::Result::Ok(Iso3166CountryCode::Ni),
            "NL" => std::result::Result::Ok(Iso3166CountryCode::Nl),
            "NO" => std::result::Result::Ok(Iso3166CountryCode::No),
            "NP" => std::result::Result::Ok(Iso3166CountryCode::Np),
            "NR" => std::result::Result::Ok(Iso3166CountryCode::Nr),
            "NU" => std::result::Result::Ok(Iso3166CountryCode::Nu),
            "NZ" => std::result::Result::Ok(Iso3166CountryCode::Nz),
            "OM" => std::result::Result::Ok(Iso3166CountryCode::Om),
            "PA" => std::result::Result::Ok(Iso3166CountryCode::Pa),
            "PE" => std::result::Result::Ok(Iso3166CountryCode::Pe),
            "PF" => std::result::Result::Ok(Iso3166CountryCode::Pf),
            "PG" => std::result::Result::Ok(Iso3166CountryCode::Pg),
            "PH" => std::result::Result::Ok(Iso3166CountryCode::Ph),
            "PK" => std::result::Result::Ok(Iso3166CountryCode::Pk),
            "PL" => std::result::Result::Ok(Iso3166CountryCode::Pl),
            "PM" => std::result::Result::Ok(Iso3166CountryCode::Pm),
            "PN" => std::result::Result::Ok(Iso3166CountryCode::Pn),
            "PR" => std::result::Result::Ok(Iso3166CountryCode::Pr),
            "PS" => std::result::Result::Ok(Iso3166CountryCode::Ps),
            "PT" => std::result::Result::Ok(Iso3166CountryCode::Pt),
            "PW" => std::result::Result::Ok(Iso3166CountryCode::Pw),
            "PY" => std::result::Result::Ok(Iso3166CountryCode::Py),
            "QA" => std::result::Result::Ok(Iso3166CountryCode::Qa),
            "RE" => std::result::Result::Ok(Iso3166CountryCode::Re),
            "RO" => std::result::Result::Ok(Iso3166CountryCode::Ro),
            "RS" => std::result::Result::Ok(Iso3166CountryCode::Rs),
            "RU" => std::result::Result::Ok(Iso3166CountryCode::Ru),
            "RW" => std::result::Result::Ok(Iso3166CountryCode::Rw),
            "SA" => std::result::Result::Ok(Iso3166CountryCode::Sa),
            "SB" => std::result::Result::Ok(Iso3166CountryCode::Sb),
            "SC" => std::result::Result::Ok(Iso3166CountryCode::Sc),
            "SD" => std::result::Result::Ok(Iso3166CountryCode::Sd),
            "SE" => std::result::Result::Ok(Iso3166CountryCode::Se),
            "SG" => std::result::Result::Ok(Iso3166CountryCode::Sg),
            "SH" => std::result::Result::Ok(Iso3166CountryCode::Sh),
            "SI" => std::result::Result::Ok(Iso3166CountryCode::Si),
            "SJ" => std::result::Result::Ok(Iso3166CountryCode::Sj),
            "SK" => std::result::Result::Ok(Iso3166CountryCode::Sk),
            "SL" => std::result::Result::Ok(Iso3166CountryCode::Sl),
            "SM" => std::result::Result::Ok(Iso3166CountryCode::Sm),
            "SN" => std::result::Result::Ok(Iso3166CountryCode::Sn),
            "SO" => std::result::Result::Ok(Iso3166CountryCode::So),
            "SR" => std::result::Result::Ok(Iso3166CountryCode::Sr),
            "SS" => std::result::Result::Ok(Iso3166CountryCode::Ss),
            "ST" => std::result::Result::Ok(Iso3166CountryCode::St),
            "SV" => std::result::Result::Ok(Iso3166CountryCode::Sv),
            "SX" => std::result::Result::Ok(Iso3166CountryCode::Sx),
            "SY" => std::result::Result::Ok(Iso3166CountryCode::Sy),
            "SZ" => std::result::Result::Ok(Iso3166CountryCode::Sz),
            "TC" => std::result::Result::Ok(Iso3166CountryCode::Tc),
            "TD" => std::result::Result::Ok(Iso3166CountryCode::Td),
            "TF" => std::result::Result::Ok(Iso3166CountryCode::Tf),
            "TG" => std::result::Result::Ok(Iso3166CountryCode::Tg),
            "TH" => std::result::Result::Ok(Iso3166CountryCode::Th),
            "TJ" => std::result::Result::Ok(Iso3166CountryCode::Tj),
            "TK" => std::result::Result::Ok(Iso3166CountryCode::Tk),
            "TL" => std::result::Result::Ok(Iso3166CountryCode::Tl),
            "TM" => std::result::Result::Ok(Iso3166CountryCode::Tm),
            "TN" => std::result::Result::Ok(Iso3166CountryCode::Tn),
            "TO" => std::result::Result::Ok(Iso3166CountryCode::To),
            "TR" => std::result::Result::Ok(Iso3166CountryCode::Tr),
            "TT" => std::result::Result::Ok(Iso3166CountryCode::Tt),
            "TV" => std::result::Result::Ok(Iso3166CountryCode::Tv),
            "TW" => std::result::Result::Ok(Iso3166CountryCode::Tw),
            "TZ" => std::result::Result::Ok(Iso3166CountryCode::Tz),
            "UA" => std::result::Result::Ok(Iso3166CountryCode::Ua),
            "UG" => std::result::Result::Ok(Iso3166CountryCode::Ug),
            "UM" => std::result::Result::Ok(Iso3166CountryCode::Um),
            "US" => std::result::Result::Ok(Iso3166CountryCode::Us),
            "UY" => std::result::Result::Ok(Iso3166CountryCode::Uy),
            "UZ" => std::result::Result::Ok(Iso3166CountryCode::Uz),
            "VA" => std::result::Result::Ok(Iso3166CountryCode::Va),
            "VC" => std::result::Result::Ok(Iso3166CountryCode::Vc),
            "VE" => std::result::Result::Ok(Iso3166CountryCode::Ve),
            "VG" => std::result::Result::Ok(Iso3166CountryCode::Vg),
            "VI" => std::result::Result::Ok(Iso3166CountryCode::Vi),
            "VN" => std::result::Result::Ok(Iso3166CountryCode::Vn),
            "VU" => std::result::Result::Ok(Iso3166CountryCode::Vu),
            "WF" => std::result::Result::Ok(Iso3166CountryCode::Wf),
            "WS" => std::result::Result::Ok(Iso3166CountryCode::Ws),
            "YE" => std::result::Result::Ok(Iso3166CountryCode::Ye),
            "YT" => std::result::Result::Ok(Iso3166CountryCode::Yt),
            "ZA" => std::result::Result::Ok(Iso3166CountryCode::Za),
            "ZM" => std::result::Result::Ok(Iso3166CountryCode::Zm),
            "ZW" => std::result::Result::Ok(Iso3166CountryCode::Zw),
            _ => std::result::Result::Err(format!(r#"Value not valid: {s}"#)),
        }
    }
}
/// Currency, fund and precious metal codes effective from March 31, 2025 per [ISO 4217 Currency Code Maintenance](https://www.six-group.com/en/products-services/financial-information/data-standards.html). On March 31, 2025 the Netherlands Antillean Guilder (ANG) for Curacao and Sint Maarten expires and is deprecated and replaced with Caribbean Guilder (XCG)
/// Enumeration of values.
/// Since this enum's variants do not hold data, we can easily define them as `#[repr(C)]`
/// which helps with FFI.
#[allow(non_camel_case_types, clippy::large_enum_variant)]
#[repr(C)]
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
#[cfg_attr(feature = "conversion", derive(frunk_enum_derive::LabelledGenericEnum))]
pub enum Iso4217CurrencyCode {
    #[serde(rename = "AED")]
    Aed,
    #[serde(rename = "AFN")]
    Afn,
    #[serde(rename = "ALL")]
    All,
    #[serde(rename = "AMD")]
    Amd,
    #[serde(rename = "ANG")]
    Ang,
    #[serde(rename = "AOA")]
    Aoa,
    #[serde(rename = "ARS")]
    Ars,
    #[serde(rename = "AUD")]
    Aud,
    #[serde(rename = "AWG")]
    Awg,
    #[serde(rename = "AZN")]
    Azn,
    #[serde(rename = "BAM")]
    Bam,
    #[serde(rename = "BBD")]
    Bbd,
    #[serde(rename = "BDT")]
    Bdt,
    #[serde(rename = "BGN")]
    Bgn,
    #[serde(rename = "BHD")]
    Bhd,
    #[serde(rename = "BIF")]
    Bif,
    #[serde(rename = "BMD")]
    Bmd,
    #[serde(rename = "BND")]
    Bnd,
    #[serde(rename = "BOB")]
    Bob,
    #[serde(rename = "BOV")]
    Bov,
    #[serde(rename = "BRL")]
    Brl,
    #[serde(rename = "BSD")]
    Bsd,
    #[serde(rename = "BTN")]
    Btn,
    #[serde(rename = "BWP")]
    Bwp,
    #[serde(rename = "BYN")]
    Byn,
    #[serde(rename = "BZD")]
    Bzd,
    #[serde(rename = "CAD")]
    Cad,
    #[serde(rename = "CDF")]
    Cdf,
    #[serde(rename = "CHE")]
    Che,
    #[serde(rename = "CHF")]
    Chf,
    #[serde(rename = "CHW")]
    Chw,
    #[serde(rename = "CLF")]
    Clf,
    #[serde(rename = "CLP")]
    Clp,
    #[serde(rename = "CNY")]
    Cny,
    #[serde(rename = "COP")]
    Cop,
    #[serde(rename = "COU")]
    Cou,
    #[serde(rename = "CRC")]
    Crc,
    #[serde(rename = "CUC")]
    Cuc,
    #[serde(rename = "CUP")]
    Cup,
    #[serde(rename = "CVE")]
    Cve,
    #[serde(rename = "CZK")]
    Czk,
    #[serde(rename = "DJF")]
    Djf,
    #[serde(rename = "DKK")]
    Dkk,
    #[serde(rename = "DOP")]
    Dop,
    #[serde(rename = "DZD")]
    Dzd,
    #[serde(rename = "EGP")]
    Egp,
    #[serde(rename = "ERN")]
    Ern,
    #[serde(rename = "ETB")]
    Etb,
    #[serde(rename = "EUR")]
    Eur,
    #[serde(rename = "FJD")]
    Fjd,
    #[serde(rename = "FKP")]
    Fkp,
    #[serde(rename = "GBP")]
    Gbp,
    #[serde(rename = "GEL")]
    Gel,
    #[serde(rename = "GHS")]
    Ghs,
    #[serde(rename = "GIP")]
    Gip,
    #[serde(rename = "GMD")]
    Gmd,
    #[serde(rename = "GNF")]
    Gnf,
    #[serde(rename = "GTQ")]
    Gtq,
    #[serde(rename = "GYD")]
    Gyd,
    #[serde(rename = "HKD")]
    Hkd,
    #[serde(rename = "HNL")]
    Hnl,
    #[serde(rename = "HTG")]
    Htg,
    #[serde(rename = "HUF")]
    Huf,
    #[serde(rename = "IDR")]
    Idr,
    #[serde(rename = "ILS")]
    Ils,
    #[serde(rename = "INR")]
    Inr,
    #[serde(rename = "IQD")]
    Iqd,
    #[serde(rename = "IRR")]
    Irr,
    #[serde(rename = "ISK")]
    Isk,
    #[serde(rename = "JMD")]
    Jmd,
    #[serde(rename = "JOD")]
    Jod,
    #[serde(rename = "JPY")]
    Jpy,
    #[serde(rename = "KES")]
    Kes,
    #[serde(rename = "KGS")]
    Kgs,
    #[serde(rename = "KHR")]
    Khr,
    #[serde(rename = "KMF")]
    Kmf,
    #[serde(rename = "KPW")]
    Kpw,
    #[serde(rename = "KRW")]
    Krw,
    #[serde(rename = "KWD")]
    Kwd,
    #[serde(rename = "KYD")]
    Kyd,
    #[serde(rename = "KZT")]
    Kzt,
    #[serde(rename = "LAK")]
    Lak,
    #[serde(rename = "LBP")]
    Lbp,
    #[serde(rename = "LKR")]
    Lkr,
    #[serde(rename = "LRD")]
    Lrd,
    #[serde(rename = "LSL")]
    Lsl,
    #[serde(rename = "LYD")]
    Lyd,
    #[serde(rename = "MAD")]
    Mad,
    #[serde(rename = "MDL")]
    Mdl,
    #[serde(rename = "MGA")]
    Mga,
    #[serde(rename = "MKD")]
    Mkd,
    #[serde(rename = "MMK")]
    Mmk,
    #[serde(rename = "MNT")]
    Mnt,
    #[serde(rename = "MOP")]
    Mop,
    #[serde(rename = "MRU")]
    Mru,
    #[serde(rename = "MUR")]
    Mur,
    #[serde(rename = "MVR")]
    Mvr,
    #[serde(rename = "MWK")]
    Mwk,
    #[serde(rename = "MXN")]
    Mxn,
    #[serde(rename = "MXV")]
    Mxv,
    #[serde(rename = "MYR")]
    Myr,
    #[serde(rename = "MZN")]
    Mzn,
    #[serde(rename = "NAD")]
    Nad,
    #[serde(rename = "NGN")]
    Ngn,
    #[serde(rename = "NIO")]
    Nio,
    #[serde(rename = "NOK")]
    Nok,
    #[serde(rename = "NPR")]
    Npr,
    #[serde(rename = "NZD")]
    Nzd,
    #[serde(rename = "OMR")]
    Omr,
    #[serde(rename = "PAB")]
    Pab,
    #[serde(rename = "PEN")]
    Pen,
    #[serde(rename = "PGK")]
    Pgk,
    #[serde(rename = "PHP")]
    Php,
    #[serde(rename = "PKR")]
    Pkr,
    #[serde(rename = "PLN")]
    Pln,
    #[serde(rename = "PYG")]
    Pyg,
    #[serde(rename = "QAR")]
    Qar,
    #[serde(rename = "RON")]
    Ron,
    #[serde(rename = "RSD")]
    Rsd,
    #[serde(rename = "RUB")]
    Rub,
    #[serde(rename = "RWF")]
    Rwf,
    #[serde(rename = "SAR")]
    Sar,
    #[serde(rename = "SBD")]
    Sbd,
    #[serde(rename = "SCR")]
    Scr,
    #[serde(rename = "SDG")]
    Sdg,
    #[serde(rename = "SEK")]
    Sek,
    #[serde(rename = "SGD")]
    Sgd,
    #[serde(rename = "SHP")]
    Shp,
    #[serde(rename = "SLE")]
    Sle,
    #[serde(rename = "SLL")]
    Sll,
    #[serde(rename = "SOS")]
    Sos,
    #[serde(rename = "SRD")]
    Srd,
    #[serde(rename = "SSP")]
    Ssp,
    #[serde(rename = "STN")]
    Stn,
    #[serde(rename = "SVC")]
    Svc,
    #[serde(rename = "SYP")]
    Syp,
    #[serde(rename = "SZL")]
    Szl,
    #[serde(rename = "THB")]
    Thb,
    #[serde(rename = "TJS")]
    Tjs,
    #[serde(rename = "TMT")]
    Tmt,
    #[serde(rename = "TND")]
    Tnd,
    #[serde(rename = "TOP")]
    Top,
    #[serde(rename = "TRY")]
    Try,
    #[serde(rename = "TTD")]
    Ttd,
    #[serde(rename = "TWD")]
    Twd,
    #[serde(rename = "TZS")]
    Tzs,
    #[serde(rename = "UAH")]
    Uah,
    #[serde(rename = "UGX")]
    Ugx,
    #[serde(rename = "USD")]
    Usd,
    #[serde(rename = "USN")]
    Usn,
    #[serde(rename = "UYI")]
    Uyi,
    #[serde(rename = "UYU")]
    Uyu,
    #[serde(rename = "UYW")]
    Uyw,
    #[serde(rename = "UZS")]
    Uzs,
    #[serde(rename = "VED")]
    Ved,
    #[serde(rename = "VES")]
    Ves,
    #[serde(rename = "VND")]
    Vnd,
    #[serde(rename = "VUV")]
    Vuv,
    #[serde(rename = "WST")]
    Wst,
    #[serde(rename = "XAF")]
    Xaf,
    #[serde(rename = "XAG")]
    Xag,
    #[serde(rename = "XAU")]
    Xau,
    #[serde(rename = "XBA")]
    Xba,
    #[serde(rename = "XBB")]
    Xbb,
    #[serde(rename = "XBC")]
    Xbc,
    #[serde(rename = "XBD")]
    Xbd,
    #[serde(rename = "XCD")]
    Xcd,
    #[serde(rename = "XCG")]
    Xcg,
    #[serde(rename = "XDR")]
    Xdr,
    #[serde(rename = "XOF")]
    Xof,
    #[serde(rename = "XPD")]
    Xpd,
    #[serde(rename = "XPF")]
    Xpf,
    #[serde(rename = "XPT")]
    Xpt,
    #[serde(rename = "XSU")]
    Xsu,
    #[serde(rename = "XTS")]
    Xts,
    #[serde(rename = "XUA")]
    Xua,
    #[serde(rename = "XXX")]
    Xxx,
    #[serde(rename = "YER")]
    Yer,
    #[serde(rename = "ZAR")]
    Zar,
    #[serde(rename = "ZMW")]
    Zmw,
    #[serde(rename = "ZWG")]
    Zwg,
    #[serde(rename = "ZWL")]
    Zwl,
}
impl validator::Validate for Iso4217CurrencyCode {
    fn validate(&self) -> std::result::Result<(), validator::ValidationErrors> {
        std::result::Result::Ok(())
    }
}
impl std::fmt::Display for Iso4217CurrencyCode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match *self {
            Iso4217CurrencyCode::Aed => write!(f, "AED"),
            Iso4217CurrencyCode::Afn => write!(f, "AFN"),
            Iso4217CurrencyCode::All => write!(f, "ALL"),
            Iso4217CurrencyCode::Amd => write!(f, "AMD"),
            Iso4217CurrencyCode::Ang => write!(f, "ANG"),
            Iso4217CurrencyCode::Aoa => write!(f, "AOA"),
            Iso4217CurrencyCode::Ars => write!(f, "ARS"),
            Iso4217CurrencyCode::Aud => write!(f, "AUD"),
            Iso4217CurrencyCode::Awg => write!(f, "AWG"),
            Iso4217CurrencyCode::Azn => write!(f, "AZN"),
            Iso4217CurrencyCode::Bam => write!(f, "BAM"),
            Iso4217CurrencyCode::Bbd => write!(f, "BBD"),
            Iso4217CurrencyCode::Bdt => write!(f, "BDT"),
            Iso4217CurrencyCode::Bgn => write!(f, "BGN"),
            Iso4217CurrencyCode::Bhd => write!(f, "BHD"),
            Iso4217CurrencyCode::Bif => write!(f, "BIF"),
            Iso4217CurrencyCode::Bmd => write!(f, "BMD"),
            Iso4217CurrencyCode::Bnd => write!(f, "BND"),
            Iso4217CurrencyCode::Bob => write!(f, "BOB"),
            Iso4217CurrencyCode::Bov => write!(f, "BOV"),
            Iso4217CurrencyCode::Brl => write!(f, "BRL"),
            Iso4217CurrencyCode::Bsd => write!(f, "BSD"),
            Iso4217CurrencyCode::Btn => write!(f, "BTN"),
            Iso4217CurrencyCode::Bwp => write!(f, "BWP"),
            Iso4217CurrencyCode::Byn => write!(f, "BYN"),
            Iso4217CurrencyCode::Bzd => write!(f, "BZD"),
            Iso4217CurrencyCode::Cad => write!(f, "CAD"),
            Iso4217CurrencyCode::Cdf => write!(f, "CDF"),
            Iso4217CurrencyCode::Che => write!(f, "CHE"),
            Iso4217CurrencyCode::Chf => write!(f, "CHF"),
            Iso4217CurrencyCode::Chw => write!(f, "CHW"),
            Iso4217CurrencyCode::Clf => write!(f, "CLF"),
            Iso4217CurrencyCode::Clp => write!(f, "CLP"),
            Iso4217CurrencyCode::Cny => write!(f, "CNY"),
            Iso4217CurrencyCode::Cop => write!(f, "COP"),
            Iso4217CurrencyCode::Cou => write!(f, "COU"),
            Iso4217CurrencyCode::Crc => write!(f, "CRC"),
            Iso4217CurrencyCode::Cuc => write!(f, "CUC"),
            Iso4217CurrencyCode::Cup => write!(f, "CUP"),
            Iso4217CurrencyCode::Cve => write!(f, "CVE"),
            Iso4217CurrencyCode::Czk => write!(f, "CZK"),
            Iso4217CurrencyCode::Djf => write!(f, "DJF"),
            Iso4217CurrencyCode::Dkk => write!(f, "DKK"),
            Iso4217CurrencyCode::Dop => write!(f, "DOP"),
            Iso4217CurrencyCode::Dzd => write!(f, "DZD"),
            Iso4217CurrencyCode::Egp => write!(f, "EGP"),
            Iso4217CurrencyCode::Ern => write!(f, "ERN"),
            Iso4217CurrencyCode::Etb => write!(f, "ETB"),
            Iso4217CurrencyCode::Eur => write!(f, "EUR"),
            Iso4217CurrencyCode::Fjd => write!(f, "FJD"),
            Iso4217CurrencyCode::Fkp => write!(f, "FKP"),
            Iso4217CurrencyCode::Gbp => write!(f, "GBP"),
            Iso4217CurrencyCode::Gel => write!(f, "GEL"),
            Iso4217CurrencyCode::Ghs => write!(f, "GHS"),
            Iso4217CurrencyCode::Gip => write!(f, "GIP"),
            Iso4217CurrencyCode::Gmd => write!(f, "GMD"),
            Iso4217CurrencyCode::Gnf => write!(f, "GNF"),
            Iso4217CurrencyCode::Gtq => write!(f, "GTQ"),
            Iso4217CurrencyCode::Gyd => write!(f, "GYD"),
            Iso4217CurrencyCode::Hkd => write!(f, "HKD"),
            Iso4217CurrencyCode::Hnl => write!(f, "HNL"),
            Iso4217CurrencyCode::Htg => write!(f, "HTG"),
            Iso4217CurrencyCode::Huf => write!(f, "HUF"),
            Iso4217CurrencyCode::Idr => write!(f, "IDR"),
            Iso4217CurrencyCode::Ils => write!(f, "ILS"),
            Iso4217CurrencyCode::Inr => write!(f, "INR"),
            Iso4217CurrencyCode::Iqd => write!(f, "IQD"),
            Iso4217CurrencyCode::Irr => write!(f, "IRR"),
            Iso4217CurrencyCode::Isk => write!(f, "ISK"),
            Iso4217CurrencyCode::Jmd => write!(f, "JMD"),
            Iso4217CurrencyCode::Jod => write!(f, "JOD"),
            Iso4217CurrencyCode::Jpy => write!(f, "JPY"),
            Iso4217CurrencyCode::Kes => write!(f, "KES"),
            Iso4217CurrencyCode::Kgs => write!(f, "KGS"),
            Iso4217CurrencyCode::Khr => write!(f, "KHR"),
            Iso4217CurrencyCode::Kmf => write!(f, "KMF"),
            Iso4217CurrencyCode::Kpw => write!(f, "KPW"),
            Iso4217CurrencyCode::Krw => write!(f, "KRW"),
            Iso4217CurrencyCode::Kwd => write!(f, "KWD"),
            Iso4217CurrencyCode::Kyd => write!(f, "KYD"),
            Iso4217CurrencyCode::Kzt => write!(f, "KZT"),
            Iso4217CurrencyCode::Lak => write!(f, "LAK"),
            Iso4217CurrencyCode::Lbp => write!(f, "LBP"),
            Iso4217CurrencyCode::Lkr => write!(f, "LKR"),
            Iso4217CurrencyCode::Lrd => write!(f, "LRD"),
            Iso4217CurrencyCode::Lsl => write!(f, "LSL"),
            Iso4217CurrencyCode::Lyd => write!(f, "LYD"),
            Iso4217CurrencyCode::Mad => write!(f, "MAD"),
            Iso4217CurrencyCode::Mdl => write!(f, "MDL"),
            Iso4217CurrencyCode::Mga => write!(f, "MGA"),
            Iso4217CurrencyCode::Mkd => write!(f, "MKD"),
            Iso4217CurrencyCode::Mmk => write!(f, "MMK"),
            Iso4217CurrencyCode::Mnt => write!(f, "MNT"),
            Iso4217CurrencyCode::Mop => write!(f, "MOP"),
            Iso4217CurrencyCode::Mru => write!(f, "MRU"),
            Iso4217CurrencyCode::Mur => write!(f, "MUR"),
            Iso4217CurrencyCode::Mvr => write!(f, "MVR"),
            Iso4217CurrencyCode::Mwk => write!(f, "MWK"),
            Iso4217CurrencyCode::Mxn => write!(f, "MXN"),
            Iso4217CurrencyCode::Mxv => write!(f, "MXV"),
            Iso4217CurrencyCode::Myr => write!(f, "MYR"),
            Iso4217CurrencyCode::Mzn => write!(f, "MZN"),
            Iso4217CurrencyCode::Nad => write!(f, "NAD"),
            Iso4217CurrencyCode::Ngn => write!(f, "NGN"),
            Iso4217CurrencyCode::Nio => write!(f, "NIO"),
            Iso4217CurrencyCode::Nok => write!(f, "NOK"),
            Iso4217CurrencyCode::Npr => write!(f, "NPR"),
            Iso4217CurrencyCode::Nzd => write!(f, "NZD"),
            Iso4217CurrencyCode::Omr => write!(f, "OMR"),
            Iso4217CurrencyCode::Pab => write!(f, "PAB"),
            Iso4217CurrencyCode::Pen => write!(f, "PEN"),
            Iso4217CurrencyCode::Pgk => write!(f, "PGK"),
            Iso4217CurrencyCode::Php => write!(f, "PHP"),
            Iso4217CurrencyCode::Pkr => write!(f, "PKR"),
            Iso4217CurrencyCode::Pln => write!(f, "PLN"),
            Iso4217CurrencyCode::Pyg => write!(f, "PYG"),
            Iso4217CurrencyCode::Qar => write!(f, "QAR"),
            Iso4217CurrencyCode::Ron => write!(f, "RON"),
            Iso4217CurrencyCode::Rsd => write!(f, "RSD"),
            Iso4217CurrencyCode::Rub => write!(f, "RUB"),
            Iso4217CurrencyCode::Rwf => write!(f, "RWF"),
            Iso4217CurrencyCode::Sar => write!(f, "SAR"),
            Iso4217CurrencyCode::Sbd => write!(f, "SBD"),
            Iso4217CurrencyCode::Scr => write!(f, "SCR"),
            Iso4217CurrencyCode::Sdg => write!(f, "SDG"),
            Iso4217CurrencyCode::Sek => write!(f, "SEK"),
            Iso4217CurrencyCode::Sgd => write!(f, "SGD"),
            Iso4217CurrencyCode::Shp => write!(f, "SHP"),
            Iso4217CurrencyCode::Sle => write!(f, "SLE"),
            Iso4217CurrencyCode::Sll => write!(f, "SLL"),
            Iso4217CurrencyCode::Sos => write!(f, "SOS"),
            Iso4217CurrencyCode::Srd => write!(f, "SRD"),
            Iso4217CurrencyCode::Ssp => write!(f, "SSP"),
            Iso4217CurrencyCode::Stn => write!(f, "STN"),
            Iso4217CurrencyCode::Svc => write!(f, "SVC"),
            Iso4217CurrencyCode::Syp => write!(f, "SYP"),
            Iso4217CurrencyCode::Szl => write!(f, "SZL"),
            Iso4217CurrencyCode::Thb => write!(f, "THB"),
            Iso4217CurrencyCode::Tjs => write!(f, "TJS"),
            Iso4217CurrencyCode::Tmt => write!(f, "TMT"),
            Iso4217CurrencyCode::Tnd => write!(f, "TND"),
            Iso4217CurrencyCode::Top => write!(f, "TOP"),
            Iso4217CurrencyCode::Try => write!(f, "TRY"),
            Iso4217CurrencyCode::Ttd => write!(f, "TTD"),
            Iso4217CurrencyCode::Twd => write!(f, "TWD"),
            Iso4217CurrencyCode::Tzs => write!(f, "TZS"),
            Iso4217CurrencyCode::Uah => write!(f, "UAH"),
            Iso4217CurrencyCode::Ugx => write!(f, "UGX"),
            Iso4217CurrencyCode::Usd => write!(f, "USD"),
            Iso4217CurrencyCode::Usn => write!(f, "USN"),
            Iso4217CurrencyCode::Uyi => write!(f, "UYI"),
            Iso4217CurrencyCode::Uyu => write!(f, "UYU"),
            Iso4217CurrencyCode::Uyw => write!(f, "UYW"),
            Iso4217CurrencyCode::Uzs => write!(f, "UZS"),
            Iso4217CurrencyCode::Ved => write!(f, "VED"),
            Iso4217CurrencyCode::Ves => write!(f, "VES"),
            Iso4217CurrencyCode::Vnd => write!(f, "VND"),
            Iso4217CurrencyCode::Vuv => write!(f, "VUV"),
            Iso4217CurrencyCode::Wst => write!(f, "WST"),
            Iso4217CurrencyCode::Xaf => write!(f, "XAF"),
            Iso4217CurrencyCode::Xag => write!(f, "XAG"),
            Iso4217CurrencyCode::Xau => write!(f, "XAU"),
            Iso4217CurrencyCode::Xba => write!(f, "XBA"),
            Iso4217CurrencyCode::Xbb => write!(f, "XBB"),
            Iso4217CurrencyCode::Xbc => write!(f, "XBC"),
            Iso4217CurrencyCode::Xbd => write!(f, "XBD"),
            Iso4217CurrencyCode::Xcd => write!(f, "XCD"),
            Iso4217CurrencyCode::Xcg => write!(f, "XCG"),
            Iso4217CurrencyCode::Xdr => write!(f, "XDR"),
            Iso4217CurrencyCode::Xof => write!(f, "XOF"),
            Iso4217CurrencyCode::Xpd => write!(f, "XPD"),
            Iso4217CurrencyCode::Xpf => write!(f, "XPF"),
            Iso4217CurrencyCode::Xpt => write!(f, "XPT"),
            Iso4217CurrencyCode::Xsu => write!(f, "XSU"),
            Iso4217CurrencyCode::Xts => write!(f, "XTS"),
            Iso4217CurrencyCode::Xua => write!(f, "XUA"),
            Iso4217CurrencyCode::Xxx => write!(f, "XXX"),
            Iso4217CurrencyCode::Yer => write!(f, "YER"),
            Iso4217CurrencyCode::Zar => write!(f, "ZAR"),
            Iso4217CurrencyCode::Zmw => write!(f, "ZMW"),
            Iso4217CurrencyCode::Zwg => write!(f, "ZWG"),
            Iso4217CurrencyCode::Zwl => write!(f, "ZWL"),
        }
    }
}
impl std::str::FromStr for Iso4217CurrencyCode {
    type Err = String;
    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        match s {
            "AED" => std::result::Result::Ok(Iso4217CurrencyCode::Aed),
            "AFN" => std::result::Result::Ok(Iso4217CurrencyCode::Afn),
            "ALL" => std::result::Result::Ok(Iso4217CurrencyCode::All),
            "AMD" => std::result::Result::Ok(Iso4217CurrencyCode::Amd),
            "ANG" => std::result::Result::Ok(Iso4217CurrencyCode::Ang),
            "AOA" => std::result::Result::Ok(Iso4217CurrencyCode::Aoa),
            "ARS" => std::result::Result::Ok(Iso4217CurrencyCode::Ars),
            "AUD" => std::result::Result::Ok(Iso4217CurrencyCode::Aud),
            "AWG" => std::result::Result::Ok(Iso4217CurrencyCode::Awg),
            "AZN" => std::result::Result::Ok(Iso4217CurrencyCode::Azn),
            "BAM" => std::result::Result::Ok(Iso4217CurrencyCode::Bam),
            "BBD" => std::result::Result::Ok(Iso4217CurrencyCode::Bbd),
            "BDT" => std::result::Result::Ok(Iso4217CurrencyCode::Bdt),
            "BGN" => std::result::Result::Ok(Iso4217CurrencyCode::Bgn),
            "BHD" => std::result::Result::Ok(Iso4217CurrencyCode::Bhd),
            "BIF" => std::result::Result::Ok(Iso4217CurrencyCode::Bif),
            "BMD" => std::result::Result::Ok(Iso4217CurrencyCode::Bmd),
            "BND" => std::result::Result::Ok(Iso4217CurrencyCode::Bnd),
            "BOB" => std::result::Result::Ok(Iso4217CurrencyCode::Bob),
            "BOV" => std::result::Result::Ok(Iso4217CurrencyCode::Bov),
            "BRL" => std::result::Result::Ok(Iso4217CurrencyCode::Brl),
            "BSD" => std::result::Result::Ok(Iso4217CurrencyCode::Bsd),
            "BTN" => std::result::Result::Ok(Iso4217CurrencyCode::Btn),
            "BWP" => std::result::Result::Ok(Iso4217CurrencyCode::Bwp),
            "BYN" => std::result::Result::Ok(Iso4217CurrencyCode::Byn),
            "BZD" => std::result::Result::Ok(Iso4217CurrencyCode::Bzd),
            "CAD" => std::result::Result::Ok(Iso4217CurrencyCode::Cad),
            "CDF" => std::result::Result::Ok(Iso4217CurrencyCode::Cdf),
            "CHE" => std::result::Result::Ok(Iso4217CurrencyCode::Che),
            "CHF" => std::result::Result::Ok(Iso4217CurrencyCode::Chf),
            "CHW" => std::result::Result::Ok(Iso4217CurrencyCode::Chw),
            "CLF" => std::result::Result::Ok(Iso4217CurrencyCode::Clf),
            "CLP" => std::result::Result::Ok(Iso4217CurrencyCode::Clp),
            "CNY" => std::result::Result::Ok(Iso4217CurrencyCode::Cny),
            "COP" => std::result::Result::Ok(Iso4217CurrencyCode::Cop),
            "COU" => std::result::Result::Ok(Iso4217CurrencyCode::Cou),
            "CRC" => std::result::Result::Ok(Iso4217CurrencyCode::Crc),
            "CUC" => std::result::Result::Ok(Iso4217CurrencyCode::Cuc),
            "CUP" => std::result::Result::Ok(Iso4217CurrencyCode::Cup),
            "CVE" => std::result::Result::Ok(Iso4217CurrencyCode::Cve),
            "CZK" => std::result::Result::Ok(Iso4217CurrencyCode::Czk),
            "DJF" => std::result::Result::Ok(Iso4217CurrencyCode::Djf),
            "DKK" => std::result::Result::Ok(Iso4217CurrencyCode::Dkk),
            "DOP" => std::result::Result::Ok(Iso4217CurrencyCode::Dop),
            "DZD" => std::result::Result::Ok(Iso4217CurrencyCode::Dzd),
            "EGP" => std::result::Result::Ok(Iso4217CurrencyCode::Egp),
            "ERN" => std::result::Result::Ok(Iso4217CurrencyCode::Ern),
            "ETB" => std::result::Result::Ok(Iso4217CurrencyCode::Etb),
            "EUR" => std::result::Result::Ok(Iso4217CurrencyCode::Eur),
            "FJD" => std::result::Result::Ok(Iso4217CurrencyCode::Fjd),
            "FKP" => std::result::Result::Ok(Iso4217CurrencyCode::Fkp),
            "GBP" => std::result::Result::Ok(Iso4217CurrencyCode::Gbp),
            "GEL" => std::result::Result::Ok(Iso4217CurrencyCode::Gel),
            "GHS" => std::result::Result::Ok(Iso4217CurrencyCode::Ghs),
            "GIP" => std::result::Result::Ok(Iso4217CurrencyCode::Gip),
            "GMD" => std::result::Result::Ok(Iso4217CurrencyCode::Gmd),
            "GNF" => std::result::Result::Ok(Iso4217CurrencyCode::Gnf),
            "GTQ" => std::result::Result::Ok(Iso4217CurrencyCode::Gtq),
            "GYD" => std::result::Result::Ok(Iso4217CurrencyCode::Gyd),
            "HKD" => std::result::Result::Ok(Iso4217CurrencyCode::Hkd),
            "HNL" => std::result::Result::Ok(Iso4217CurrencyCode::Hnl),
            "HTG" => std::result::Result::Ok(Iso4217CurrencyCode::Htg),
            "HUF" => std::result::Result::Ok(Iso4217CurrencyCode::Huf),
            "IDR" => std::result::Result::Ok(Iso4217CurrencyCode::Idr),
            "ILS" => std::result::Result::Ok(Iso4217CurrencyCode::Ils),
            "INR" => std::result::Result::Ok(Iso4217CurrencyCode::Inr),
            "IQD" => std::result::Result::Ok(Iso4217CurrencyCode::Iqd),
            "IRR" => std::result::Result::Ok(Iso4217CurrencyCode::Irr),
            "ISK" => std::result::Result::Ok(Iso4217CurrencyCode::Isk),
            "JMD" => std::result::Result::Ok(Iso4217CurrencyCode::Jmd),
            "JOD" => std::result::Result::Ok(Iso4217CurrencyCode::Jod),
            "JPY" => std::result::Result::Ok(Iso4217CurrencyCode::Jpy),
            "KES" => std::result::Result::Ok(Iso4217CurrencyCode::Kes),
            "KGS" => std::result::Result::Ok(Iso4217CurrencyCode::Kgs),
            "KHR" => std::result::Result::Ok(Iso4217CurrencyCode::Khr),
            "KMF" => std::result::Result::Ok(Iso4217CurrencyCode::Kmf),
            "KPW" => std::result::Result::Ok(Iso4217CurrencyCode::Kpw),
            "KRW" => std::result::Result::Ok(Iso4217CurrencyCode::Krw),
            "KWD" => std::result::Result::Ok(Iso4217CurrencyCode::Kwd),
            "KYD" => std::result::Result::Ok(Iso4217CurrencyCode::Kyd),
            "KZT" => std::result::Result::Ok(Iso4217CurrencyCode::Kzt),
            "LAK" => std::result::Result::Ok(Iso4217CurrencyCode::Lak),
            "LBP" => std::result::Result::Ok(Iso4217CurrencyCode::Lbp),
            "LKR" => std::result::Result::Ok(Iso4217CurrencyCode::Lkr),
            "LRD" => std::result::Result::Ok(Iso4217CurrencyCode::Lrd),
            "LSL" => std::result::Result::Ok(Iso4217CurrencyCode::Lsl),
            "LYD" => std::result::Result::Ok(Iso4217CurrencyCode::Lyd),
            "MAD" => std::result::Result::Ok(Iso4217CurrencyCode::Mad),
            "MDL" => std::result::Result::Ok(Iso4217CurrencyCode::Mdl),
            "MGA" => std::result::Result::Ok(Iso4217CurrencyCode::Mga),
            "MKD" => std::result::Result::Ok(Iso4217CurrencyCode::Mkd),
            "MMK" => std::result::Result::Ok(Iso4217CurrencyCode::Mmk),
            "MNT" => std::result::Result::Ok(Iso4217CurrencyCode::Mnt),
            "MOP" => std::result::Result::Ok(Iso4217CurrencyCode::Mop),
            "MRU" => std::result::Result::Ok(Iso4217CurrencyCode::Mru),
            "MUR" => std::result::Result::Ok(Iso4217CurrencyCode::Mur),
            "MVR" => std::result::Result::Ok(Iso4217CurrencyCode::Mvr),
            "MWK" => std::result::Result::Ok(Iso4217CurrencyCode::Mwk),
            "MXN" => std::result::Result::Ok(Iso4217CurrencyCode::Mxn),
            "MXV" => std::result::Result::Ok(Iso4217CurrencyCode::Mxv),
            "MYR" => std::result::Result::Ok(Iso4217CurrencyCode::Myr),
            "MZN" => std::result::Result::Ok(Iso4217CurrencyCode::Mzn),
            "NAD" => std::result::Result::Ok(Iso4217CurrencyCode::Nad),
            "NGN" => std::result::Result::Ok(Iso4217CurrencyCode::Ngn),
            "NIO" => std::result::Result::Ok(Iso4217CurrencyCode::Nio),
            "NOK" => std::result::Result::Ok(Iso4217CurrencyCode::Nok),
            "NPR" => std::result::Result::Ok(Iso4217CurrencyCode::Npr),
            "NZD" => std::result::Result::Ok(Iso4217CurrencyCode::Nzd),
            "OMR" => std::result::Result::Ok(Iso4217CurrencyCode::Omr),
            "PAB" => std::result::Result::Ok(Iso4217CurrencyCode::Pab),
            "PEN" => std::result::Result::Ok(Iso4217CurrencyCode::Pen),
            "PGK" => std::result::Result::Ok(Iso4217CurrencyCode::Pgk),
            "PHP" => std::result::Result::Ok(Iso4217CurrencyCode::Php),
            "PKR" => std::result::Result::Ok(Iso4217CurrencyCode::Pkr),
            "PLN" => std::result::Result::Ok(Iso4217CurrencyCode::Pln),
            "PYG" => std::result::Result::Ok(Iso4217CurrencyCode::Pyg),
            "QAR" => std::result::Result::Ok(Iso4217CurrencyCode::Qar),
            "RON" => std::result::Result::Ok(Iso4217CurrencyCode::Ron),
            "RSD" => std::result::Result::Ok(Iso4217CurrencyCode::Rsd),
            "RUB" => std::result::Result::Ok(Iso4217CurrencyCode::Rub),
            "RWF" => std::result::Result::Ok(Iso4217CurrencyCode::Rwf),
            "SAR" => std::result::Result::Ok(Iso4217CurrencyCode::Sar),
            "SBD" => std::result::Result::Ok(Iso4217CurrencyCode::Sbd),
            "SCR" => std::result::Result::Ok(Iso4217CurrencyCode::Scr),
            "SDG" => std::result::Result::Ok(Iso4217CurrencyCode::Sdg),
            "SEK" => std::result::Result::Ok(Iso4217CurrencyCode::Sek),
            "SGD" => std::result::Result::Ok(Iso4217CurrencyCode::Sgd),
            "SHP" => std::result::Result::Ok(Iso4217CurrencyCode::Shp),
            "SLE" => std::result::Result::Ok(Iso4217CurrencyCode::Sle),
            "SLL" => std::result::Result::Ok(Iso4217CurrencyCode::Sll),
            "SOS" => std::result::Result::Ok(Iso4217CurrencyCode::Sos),
            "SRD" => std::result::Result::Ok(Iso4217CurrencyCode::Srd),
            "SSP" => std::result::Result::Ok(Iso4217CurrencyCode::Ssp),
            "STN" => std::result::Result::Ok(Iso4217CurrencyCode::Stn),
            "SVC" => std::result::Result::Ok(Iso4217CurrencyCode::Svc),
            "SYP" => std::result::Result::Ok(Iso4217CurrencyCode::Syp),
            "SZL" => std::result::Result::Ok(Iso4217CurrencyCode::Szl),
            "THB" => std::result::Result::Ok(Iso4217CurrencyCode::Thb),
            "TJS" => std::result::Result::Ok(Iso4217CurrencyCode::Tjs),
            "TMT" => std::result::Result::Ok(Iso4217CurrencyCode::Tmt),
            "TND" => std::result::Result::Ok(Iso4217CurrencyCode::Tnd),
            "TOP" => std::result::Result::Ok(Iso4217CurrencyCode::Top),
            "TRY" => std::result::Result::Ok(Iso4217CurrencyCode::Try),
            "TTD" => std::result::Result::Ok(Iso4217CurrencyCode::Ttd),
            "TWD" => std::result::Result::Ok(Iso4217CurrencyCode::Twd),
            "TZS" => std::result::Result::Ok(Iso4217CurrencyCode::Tzs),
            "UAH" => std::result::Result::Ok(Iso4217CurrencyCode::Uah),
            "UGX" => std::result::Result::Ok(Iso4217CurrencyCode::Ugx),
            "USD" => std::result::Result::Ok(Iso4217CurrencyCode::Usd),
            "USN" => std::result::Result::Ok(Iso4217CurrencyCode::Usn),
            "UYI" => std::result::Result::Ok(Iso4217CurrencyCode::Uyi),
            "UYU" => std::result::Result::Ok(Iso4217CurrencyCode::Uyu),
            "UYW" => std::result::Result::Ok(Iso4217CurrencyCode::Uyw),
            "UZS" => std::result::Result::Ok(Iso4217CurrencyCode::Uzs),
            "VED" => std::result::Result::Ok(Iso4217CurrencyCode::Ved),
            "VES" => std::result::Result::Ok(Iso4217CurrencyCode::Ves),
            "VND" => std::result::Result::Ok(Iso4217CurrencyCode::Vnd),
            "VUV" => std::result::Result::Ok(Iso4217CurrencyCode::Vuv),
            "WST" => std::result::Result::Ok(Iso4217CurrencyCode::Wst),
            "XAF" => std::result::Result::Ok(Iso4217CurrencyCode::Xaf),
            "XAG" => std::result::Result::Ok(Iso4217CurrencyCode::Xag),
            "XAU" => std::result::Result::Ok(Iso4217CurrencyCode::Xau),
            "XBA" => std::result::Result::Ok(Iso4217CurrencyCode::Xba),
            "XBB" => std::result::Result::Ok(Iso4217CurrencyCode::Xbb),
            "XBC" => std::result::Result::Ok(Iso4217CurrencyCode::Xbc),
            "XBD" => std::result::Result::Ok(Iso4217CurrencyCode::Xbd),
            "XCD" => std::result::Result::Ok(Iso4217CurrencyCode::Xcd),
            "XCG" => std::result::Result::Ok(Iso4217CurrencyCode::Xcg),
            "XDR" => std::result::Result::Ok(Iso4217CurrencyCode::Xdr),
            "XOF" => std::result::Result::Ok(Iso4217CurrencyCode::Xof),
            "XPD" => std::result::Result::Ok(Iso4217CurrencyCode::Xpd),
            "XPF" => std::result::Result::Ok(Iso4217CurrencyCode::Xpf),
            "XPT" => std::result::Result::Ok(Iso4217CurrencyCode::Xpt),
            "XSU" => std::result::Result::Ok(Iso4217CurrencyCode::Xsu),
            "XTS" => std::result::Result::Ok(Iso4217CurrencyCode::Xts),
            "XUA" => std::result::Result::Ok(Iso4217CurrencyCode::Xua),
            "XXX" => std::result::Result::Ok(Iso4217CurrencyCode::Xxx),
            "YER" => std::result::Result::Ok(Iso4217CurrencyCode::Yer),
            "ZAR" => std::result::Result::Ok(Iso4217CurrencyCode::Zar),
            "ZMW" => std::result::Result::Ok(Iso4217CurrencyCode::Zmw),
            "ZWG" => std::result::Result::Ok(Iso4217CurrencyCode::Zwg),
            "ZWL" => std::result::Result::Ok(Iso4217CurrencyCode::Zwl),
            _ => std::result::Result::Err(format!(r#"Value not valid: {s}"#)),
        }
    }
}
/// A line item within a transaction
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize, validator::Validate)]
#[cfg_attr(feature = "conversion", derive(frunk::LabelledGeneric))]
pub struct LineItem {
    /// The description of the line item
    #[serde(rename = "description")]
    #[validate(custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// The amount of money attributable to this line item
    #[serde(rename = "amount")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub amount: Option<f64>,
    /// Check number
    #[serde(rename = "checkNumber")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub check_number: Option<i32>,
    /// String of maximum length 255
    #[serde(rename = "memo")]
    #[validate(length(max = 255), custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub memo: Option<String>,
    /// A reference number
    #[serde(rename = "reference")]
    #[validate(custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reference: Option<String>,
    /// Array of image identifiers (unique to transaction) used to retrieve images of check or transaction receipt
    #[serde(rename = "imageIds")]
    #[validate(custom(function = "check_xss_vec_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub image_ids: Option<Vec<String>>,
    /// Links relative to this containing entity
    #[serde(rename = "links")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub links: Option<Vec<models::HateoasLink>>,
}
impl LineItem {
    #[allow(clippy::new_without_default, clippy::too_many_arguments)]
    pub fn new() -> LineItem {
        LineItem {
            description: None,
            amount: None,
            check_number: None,
            memo: None,
            reference: None,
            image_ids: None,
            links: None,
        }
    }
}
/// Converts the LineItem value to the Query Parameters representation (style=form, explode=false)
/// specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde serializer
impl std::fmt::Display for LineItem {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let params: Vec<Option<String>> = vec![
            self.description
                .as_ref()
                .map(|description| ["description".to_string(), description.to_string()].join(",")),
            self.amount
                .as_ref()
                .map(|amount| ["amount".to_string(), amount.to_string()].join(",")),
            self.check_number.as_ref().map(|check_number| {
                ["checkNumber".to_string(), check_number.to_string()].join(",")
            }),
            self.memo
                .as_ref()
                .map(|memo| ["memo".to_string(), memo.to_string()].join(",")),
            self.reference
                .as_ref()
                .map(|reference| ["reference".to_string(), reference.to_string()].join(",")),
            self.image_ids.as_ref().map(|image_ids| {
                [
                    "imageIds".to_string(),
                    image_ids
                        .iter()
                        .map(|x| x.to_string())
                        .collect::<Vec<_>>()
                        .join(","),
                ]
                .join(",")
            }),
        ];
        write!(
            f,
            "{}",
            params.into_iter().flatten().collect::<Vec<_>>().join(",")
        )
    }
}
/// Converts Query Parameters representation (style=form, explode=false) to a LineItem value
/// as specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde deserializer
impl std::str::FromStr for LineItem {
    type Err = String;
    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        /// An intermediate representation of the struct to use for parsing.
        #[derive(Default)]
        #[allow(dead_code)]
        struct IntermediateRep {
            pub description: Vec<String>,
            pub amount: Vec<f64>,
            pub check_number: Vec<i32>,
            pub memo: Vec<String>,
            pub reference: Vec<String>,
            pub image_ids: Vec<Vec<String>>,
            pub links: Vec<Vec<models::HateoasLink>>,
        }
        let mut intermediate_rep = IntermediateRep::default();
        let mut string_iter = s.split(',');
        let mut key_result = string_iter.next();
        while key_result.is_some() {
            let val = match string_iter.next() {
                Some(x) => x,
                None => {
                    return std::result::Result::Err(
                        "Missing value while parsing LineItem".to_string(),
                    );
                }
            };
            if let Some(key) = key_result {
                #[allow(clippy::match_single_binding)]
                match key {
                    #[allow(clippy::redundant_clone)]
                    "description" => intermediate_rep.description.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "amount" => intermediate_rep.amount.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "checkNumber" => intermediate_rep.check_number.push(
                        <i32 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "memo" => intermediate_rep.memo.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "reference" => intermediate_rep.reference.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    "imageIds" => {
                        return std::result::Result::Err(
                            "Parsing a container in this style is not supported in LineItem"
                                .to_string(),
                        );
                    }
                    "links" => {
                        return std::result::Result::Err(
                            "Parsing a container in this style is not supported in LineItem"
                                .to_string(),
                        );
                    }
                    _ => {
                        return std::result::Result::Err(
                            "Unexpected key while parsing LineItem".to_string(),
                        );
                    }
                }
            }
            key_result = string_iter.next();
        }
        std::result::Result::Ok(LineItem {
            description: intermediate_rep.description.into_iter().next(),
            amount: intermediate_rep.amount.into_iter().next(),
            check_number: intermediate_rep.check_number.into_iter().next(),
            memo: intermediate_rep.memo.into_iter().next(),
            reference: intermediate_rep.reference.into_iter().next(),
            image_ids: intermediate_rep.image_ids.into_iter().next(),
            links: intermediate_rep.links.into_iter().next(),
        })
    }
}
#[cfg(feature = "server")]
impl std::convert::TryFrom<header::IntoHeaderValue<LineItem>> for HeaderValue {
    type Error = String;
    fn try_from(
        hdr_value: header::IntoHeaderValue<LineItem>,
    ) -> std::result::Result<Self, Self::Error> {
        let hdr_value = hdr_value.to_string();
        match HeaderValue::from_str(&hdr_value) {
            std::result::Result::Ok(value) => std::result::Result::Ok(value),
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Invalid header value for LineItem - value: {hdr_value} is invalid {e}"#
            )),
        }
    }
}
#[cfg(feature = "server")]
impl std::convert::TryFrom<HeaderValue> for header::IntoHeaderValue<LineItem> {
    type Error = String;
    fn try_from(hdr_value: HeaderValue) -> std::result::Result<Self, Self::Error> {
        match hdr_value.to_str() {
            std::result::Result::Ok(value) => {
                match <LineItem as std::str::FromStr>::from_str(value) {
                    std::result::Result::Ok(value) => {
                        std::result::Result::Ok(header::IntoHeaderValue(value))
                    }
                    std::result::Result::Err(err) => std::result::Result::Err(format!(
                        r#"Unable to convert header value '{value}' into LineItem - {err}"#
                    )),
                }
            }
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Unable to convert header: {hdr_value:?} to string: {e}"#
            )),
        }
    }
}
/// To which line of business this Account or other entity belongs
/// Enumeration of values.
/// Since this enum's variants do not hold data, we can easily define them as `#[repr(C)]`
/// which helps with FFI.
#[allow(non_camel_case_types, clippy::large_enum_variant)]
#[repr(C)]
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
#[cfg_attr(feature = "conversion", derive(frunk_enum_derive::LabelledGenericEnum))]
pub enum LineOfBusinessType {
    #[serde(rename = "COMMERCIAL")]
    Commercial,
    #[serde(rename = "CONSUMER")]
    Consumer,
    #[serde(rename = "OTHER")]
    Other,
    #[serde(rename = "SMALL_BUSINESS")]
    SmallBusiness,
}
impl validator::Validate for LineOfBusinessType {
    fn validate(&self) -> std::result::Result<(), validator::ValidationErrors> {
        std::result::Result::Ok(())
    }
}
impl std::fmt::Display for LineOfBusinessType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match *self {
            LineOfBusinessType::Commercial => write!(f, "COMMERCIAL"),
            LineOfBusinessType::Consumer => write!(f, "CONSUMER"),
            LineOfBusinessType::Other => write!(f, "OTHER"),
            LineOfBusinessType::SmallBusiness => write!(f, "SMALL_BUSINESS"),
        }
    }
}
impl std::str::FromStr for LineOfBusinessType {
    type Err = String;
    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        match s {
            "COMMERCIAL" => std::result::Result::Ok(LineOfBusinessType::Commercial),
            "CONSUMER" => std::result::Result::Ok(LineOfBusinessType::Consumer),
            "OTHER" => std::result::Result::Ok(LineOfBusinessType::Other),
            "SMALL_BUSINESS" => std::result::Result::Ok(LineOfBusinessType::SmallBusiness),
            _ => std::result::Result::Err(format!(r#"Value not valid: {s}"#)),
        }
    }
}
/// A line of credit account
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize, validator::Validate)]
#[cfg_attr(feature = "conversion", derive(frunk::LabelledGeneric))]
pub struct LineOfCreditAccount {
    #[serde(rename = "accountCategory")]
    pub account_category: crate::types::Object,
    /// Value for a unique identifier
    #[serde(rename = "accountId")]
    #[validate(length(max = 256), custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub account_id: Option<String>,
    /// Present if an error was encountered while retrieving this account
    #[serde(rename = "error")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<models::Error>,
    /// Account type
    #[serde(rename = "accountType")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub account_type: Option<models::AccountType>,
    /// Full account number for the end user for this account at the owning institution. If not masked this is sensitive data which should only be exchanged if encrypted. Deprecated with FDX v6.4, instead return through the `getAccountPaymentNetworks` operation as either `identifier` of `TOKENIZED_ACCOUNT_NUMBER` or as encrypted payload with `identifier` of `ACCOUNT_NUMBER`
    #[serde(rename = "accountNumber")]
    #[validate(custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub account_number: Option<String>,
    /// Account display number for the end user's handle at the owning institution. This is to be displayed by the Interface Provider
    #[serde(rename = "accountNumberDisplay")]
    #[validate(custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub account_number_display: Option<String>,
    /// Value for a unique identifier
    #[serde(rename = "productId")]
    #[validate(length(max = 256), custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub product_id: Option<String>,
    /// Marketed product name for this account. Used in UIs to assist in account selection
    #[serde(rename = "productName")]
    #[validate(custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub product_name: Option<String>,
    /// Name given by the user. Used in UIs to assist in account selection
    #[serde(rename = "nickname")]
    #[validate(custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub nickname: Option<String>,
    /// Account status. Suggested values are: OPEN, CLOSED, PENDINGOPEN, PENDINGCLOSE, PAID, DELINQUENT, NEGATIVECURRENTBALANCE, RESTRICTED
    #[serde(rename = "status")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<models::AccountStatus>,
    /// Description of account
    #[serde(rename = "description")]
    #[validate(custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// ISO 8601 full-date in format 'YYYY-MM-DD' according to [IETF RFC 3339](https://datatracker.ietf.org/doc/html/rfc3339.html#section-5.6)
    #[serde(rename = "accountOpenDate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub account_open_date: Option<chrono::naive::NaiveDate>,
    /// ISO 8601 full-date in format 'YYYY-MM-DD' according to [IETF RFC 3339](https://datatracker.ietf.org/doc/html/rfc3339.html#section-5.6)
    #[serde(rename = "accountCloseDate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub account_close_date: Option<chrono::naive::NaiveDate>,
    /// Account currency
    #[serde(rename = "currency")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub currency: Option<models::Currency>,
    /// Array of Financial institution-specific attributes
    #[serde(rename = "fiAttributes")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fi_attributes: Option<Vec<models::FiAttribute>>,
    /// Value for a unique identifier
    #[serde(rename = "parentAccountId")]
    #[validate(length(max = 256), custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parent_account_id: Option<String>,
    /// The name of the line of business of this account, when type is OTHER
    #[serde(rename = "lineOfBusiness")]
    #[validate(custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub line_of_business: Option<String>,
    /// The enumerated line of business of this account, one of COMMERCIAL, CONSUMER, SMALL_BUSINESS, OTHER. For type OTHER, add your other line of business name in property `lineOfBusiness`
    #[serde(rename = "lineOfBusinessType")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub line_of_business_type: Option<models::LineOfBusinessType>,
    /// The routing transit number (RTN) associated with the account number at the owning institution. FDX v6.3 adds separate bankInstitutionId and bankTransitId properties and deprecates the prior approach to use this field for concatenated Canadian institution IDs. Deprecated with FDX v6.4, instead return through the `getAccountPaymentNetworks` operation as `bankId` for U.S. institutions or `bankInstitutionId` and `bankTransitId` for Canadian institutions
    #[serde(rename = "routingTransitNumber")]
    #[validate(custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub routing_transit_number: Option<String>,
    /// ASSET (positive transaction amount increases balance), LIABILITY (positive transaction amount decreases balance)
    #[serde(rename = "balanceType")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub balance_type: Option<models::BalanceType>,
    /// Contact information associated with this account. Deprecated in release V6.3.1 and will be removed in next major release. Provider should return contact in the getAccountContact operation
    #[serde(rename = "contact")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub contact: Option<models::AccountContact>,
    /// Interest Rate of Account Deprecated with v6.4 in favor of specific named rates on Account subtypes
    #[serde(rename = "interestRate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub interest_rate: Option<f64>,
    /// FIXED or VARIABLE Deprecated with v6.4 in favor of specific named rates on Account subtypes
    #[serde(rename = "interestRateType")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub interest_rate_type: Option<models::InterestRateType>,
    /// Date of account's interest rate Deprecated with v6.4 in favor of specific named rates on Account subtypes
    #[serde(rename = "interestRateAsOf")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub interest_rate_as_of: Option<chrono::DateTime<chrono::Utc>>,
    /// Previous Interest Rate of Account Deprecated with v6.4 in favor of specific named rates on Account subtypes
    #[serde(rename = "priorInterestRate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prior_interest_rate: Option<f64>,
    /// Variable rate index name such as EONIA, EURIBOR, EURREPO, FEFUND, LIBOR, PRIME, SOFR, SONIA, etc. Deprecated with v6.4 in favor of specific named rates on Account subtypes
    #[serde(rename = "interestRateIndex")]
    #[validate(custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub interest_rate_index: Option<String>,
    /// Flag that indicates if there is an early penalty for withdrawal/payoff
    #[serde(rename = "earlyPenaltyFlag")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub early_penalty_flag: Option<bool>,
    /// Account is eligible for incoming transfers from accounts at the same institution
    #[serde(rename = "transferIn")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transfer_in: Option<bool>,
    /// Account is eligible for outgoing transfers to accounts at the same institution
    #[serde(rename = "transferOut")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transfer_out: Option<bool>,
    /// Defines account's ability to participate in bill payments
    #[serde(rename = "billPayStatus")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bill_pay_status: Option<models::AccountBillPayStatus>,
    /// String of maximum length 64
    #[serde(rename = "micrNumber")]
    #[validate(length(max = 64), custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub micr_number: Option<String>,
    /// ISO 8601 full-date in format 'YYYY-MM-DD' according to [IETF RFC 3339](https://datatracker.ietf.org/doc/html/rfc3339.html#section-5.6)
    #[serde(rename = "lastActivityDate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_activity_date: Option<chrono::naive::NaiveDate>,
    /// Value for a unique identifier
    #[serde(rename = "rewardProgramId")]
    #[validate(length(max = 256), custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reward_program_id: Option<String>,
    /// Default is false. If present and true, a call to retrieve transactions will not return any further details about this account. This is an optimization that allows an FDX API server to return transactions and account details in a single call
    #[serde(rename = "transactionsIncluded")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transactions_included: Option<bool>,
    /// The country and region of the account's legal jurisdiction
    #[serde(rename = "domicile")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub domicile: Option<models::Domicile>,
    /// The Canadian 3-digit Institution (FID) associated with the account number, including leading zeros
    #[serde(rename = "bankInstitutionId")]
    #[validate(
        regex(path = *RE_LINEOFCREDITACCOUNT_BANK_INSTITUTION_ID),
        custom(function = "check_xss_string"),
    )]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bank_institution_id: Option<String>,
    /// The Canadian 5-digit Transit number associated with the account number, including leading zeros
    #[serde(rename = "bankTransitId")]
    #[validate(
        regex(path = *RE_LINEOFCREDITACCOUNT_BANK_TRANSIT_ID),
        custom(function = "check_xss_string"),
    )]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bank_transit_id: Option<String>,
    /// Payments due on the account
    #[serde(rename = "bills")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bills: Option<Vec<models::Bills>>,
    /// Array of payments scheduled
    #[serde(rename = "scheduledPayments")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scheduled_payments: Option<Vec<models::ScheduledPayments>>,
    /// The periodic interest rate on the line of credit
    #[serde(rename = "chargedInterest")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub charged_interest: Option<models::InterestRate>,
    /// ISO 8601 date-time in format 'YYYY-MM-DDThh:mm:ss.nnn[Z|[+|-]hh:mm]' according to [IETF RFC 3339](https://datatracker.ietf.org/doc/html/rfc3339.html#section-5.6)
    #[serde(rename = "balanceAsOf")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub balance_as_of: Option<chrono::DateTime<chrono::Utc>>,
    /// Credit limit
    #[serde(rename = "creditLine")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub credit_line: Option<f64>,
    /// Available credit
    #[serde(rename = "availableCredit")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub available_credit: Option<f64>,
    /// The amount of the next payment. This may differ from `minimumPaymentAmount` if the customer pays more than their minimum or pays out of cycle. This property is deprecated in favor of `amount` in `ScheduledPayments` and will be removed with a future major release
    #[serde(rename = "nextPaymentAmount")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next_payment_amount: Option<f64>,
    /// Due date of next payment. May differ from statementAmountDueDate if the customer pays out of cycle. Deprecated in favor of `date` in `ScheduledPayments`, will be removed with a future major release
    #[serde(rename = "nextPaymentDate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next_payment_date: Option<chrono::naive::NaiveDate>,
    /// Principal balance
    #[serde(rename = "principalBalance")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub principal_balance: Option<f64>,
    /// Current balance of the line of credit
    #[serde(rename = "currentBalance")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub current_balance: Option<f64>,
    /// Minimum payment amount from last statement balance, which is due at `statementAmountDueDate`. Deprecated in favor of `minimumPaymentDue` in `Bills`, will be removed with a future major release
    #[serde(rename = "minimumPaymentAmount")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub minimum_payment_amount: Option<f64>,
    /// Last payment amount. Deprecated in favor of `lastPaymentAmount` in `Bills`, will be removed with a future major release
    #[serde(rename = "lastPaymentAmount")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_payment_amount: Option<f64>,
    /// Last payment date. Deprecated in favor of `lastPaymentDate` in `Bills`, will be removed with a future major release
    #[serde(rename = "lastPaymentDate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_payment_date: Option<chrono::naive::NaiveDate>,
    /// Past Due Amount as it appears on the account. The statement past due amount should be populated in the `Bills` object
    #[serde(rename = "pastDueAmount")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub past_due_amount: Option<f64>,
    /// Final balance amount at end of last statement. Deprecated in favor of `statementBalance` in `Bills`, will be removed with a future major release
    #[serde(rename = "lastStmtBalance")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_stmt_balance: Option<f64>,
    /// Last Statement Date. Deprecated in favor of `statementDate` in `Bills`, will be removed with a future major release
    #[serde(rename = "lastStmtDate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_stmt_date: Option<chrono::naive::NaiveDate>,
    /// The payment due date listed for the statement balance. Deprecated in favor of `dueDate` in `Bills`, will be removed with a future major release
    #[serde(rename = "statementAmountDueDate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub statement_amount_due_date: Option<chrono::naive::NaiveDate>,
    /// Annual Percentage Rate for purchases
    #[serde(rename = "purchasesApr")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub purchases_apr: Option<f64>,
    /// Annual Percentage Rate for cash advances
    #[serde(rename = "advancesApr")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub advances_apr: Option<f64>,
    /// Annual Percentage Rate for balance transfers
    #[serde(rename = "transfersApr")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transfers_apr: Option<f64>,
    /// Cash advance limit
    #[serde(rename = "cashAdvanceLimit")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cash_advance_limit: Option<f64>,
    /// Available cash
    #[serde(rename = "availableCash")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub available_cash: Option<f64>,
    /// Finance charges
    #[serde(rename = "financeCharges")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub finance_charges: Option<f64>,
    /// Card network, e.g. `VISA`, `MASTERCARD`, `AMERICAN_EXPRESS`, `DISCOVER`, `INTERLINK`, `STAR` etc.
    #[serde(rename = "cardNetwork")]
    #[validate(custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub card_network: Option<String>,
    /// Any art associated to the card related to the account
    #[serde(rename = "cardArt")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub card_art: Option<models::CardArt>,
    /// Total balance of cash advances
    #[serde(rename = "cashAdvanceBalance")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cash_advance_balance: Option<f64>,
    /// Total of all balance transfer amounts
    #[serde(rename = "transferBalance")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transfer_balance: Option<f64>,
    /// Total balance of Post Purchase Installment Loans (PPIL)
    #[serde(rename = "ppilBalance")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ppil_balance: Option<f64>,
    /// If `true`, the account is currently under arbitration
    #[serde(rename = "underArbitration")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub under_arbitration: Option<bool>,
    /// Describes the current fee schedule for the account
    #[serde(rename = "feeSchedule")]
    #[validate(custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fee_schedule: Option<String>,
    /// Current annual percentage rate (APR) for Post Purchase Installment Loans (PPIL)
    #[serde(rename = "ppilApr")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ppil_apr: Option<f64>,
    /// Current annual percentage rate (APR) for Balance Transfers
    #[serde(rename = "balanceTransfersApr")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub balance_transfers_apr: Option<f64>,
    /// Current annual percentage rate (APR) for Target Rate Sales
    #[serde(rename = "targetRateSaleApr")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target_rate_sale_apr: Option<f64>,
    /// Transactions on the line-of-credit account. Deprecated in release V6.3.1 and will be removed in next major release. Transactions are returned in the `searchForAccountTransactions` operation response
    #[serde(rename = "transactions")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transactions: Option<Vec<models::LineOfCreditTransaction>>,
}
impl LineOfCreditAccount {
    #[allow(clippy::new_without_default, clippy::too_many_arguments)]
    pub fn new(account_category: crate::types::Object) -> LineOfCreditAccount {
        LineOfCreditAccount {
            account_category,
            account_id: None,
            error: None,
            account_type: None,
            account_number: None,
            account_number_display: None,
            product_id: None,
            product_name: None,
            nickname: None,
            status: None,
            description: None,
            account_open_date: None,
            account_close_date: None,
            currency: None,
            fi_attributes: None,
            parent_account_id: None,
            line_of_business: None,
            line_of_business_type: None,
            routing_transit_number: None,
            balance_type: None,
            contact: None,
            interest_rate: None,
            interest_rate_type: None,
            interest_rate_as_of: None,
            prior_interest_rate: None,
            interest_rate_index: None,
            early_penalty_flag: None,
            transfer_in: None,
            transfer_out: None,
            bill_pay_status: None,
            micr_number: None,
            last_activity_date: None,
            reward_program_id: None,
            transactions_included: None,
            domicile: None,
            bank_institution_id: None,
            bank_transit_id: None,
            bills: None,
            scheduled_payments: None,
            charged_interest: None,
            balance_as_of: None,
            credit_line: None,
            available_credit: None,
            next_payment_amount: None,
            next_payment_date: None,
            principal_balance: None,
            current_balance: None,
            minimum_payment_amount: None,
            last_payment_amount: None,
            last_payment_date: None,
            past_due_amount: None,
            last_stmt_balance: None,
            last_stmt_date: None,
            statement_amount_due_date: None,
            purchases_apr: None,
            advances_apr: None,
            transfers_apr: None,
            cash_advance_limit: None,
            available_cash: None,
            finance_charges: None,
            card_network: None,
            card_art: None,
            cash_advance_balance: None,
            transfer_balance: None,
            ppil_balance: None,
            under_arbitration: None,
            fee_schedule: None,
            ppil_apr: None,
            balance_transfers_apr: None,
            target_rate_sale_apr: None,
            transactions: None,
        }
    }
}
/// Converts the LineOfCreditAccount value to the Query Parameters representation (style=form, explode=false)
/// specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde serializer
impl std::fmt::Display for LineOfCreditAccount {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let params: Vec<Option<String>> = vec![
            self.account_id
                .as_ref()
                .map(|account_id| ["accountId".to_string(), account_id.to_string()].join(",")),
            self.account_number.as_ref().map(|account_number| {
                ["accountNumber".to_string(), account_number.to_string()].join(",")
            }),
            self.account_number_display
                .as_ref()
                .map(|account_number_display| {
                    [
                        "accountNumberDisplay".to_string(),
                        account_number_display.to_string(),
                    ]
                    .join(",")
                }),
            self.product_id
                .as_ref()
                .map(|product_id| ["productId".to_string(), product_id.to_string()].join(",")),
            self.product_name.as_ref().map(|product_name| {
                ["productName".to_string(), product_name.to_string()].join(",")
            }),
            self.nickname
                .as_ref()
                .map(|nickname| ["nickname".to_string(), nickname.to_string()].join(",")),
            self.description
                .as_ref()
                .map(|description| ["description".to_string(), description.to_string()].join(",")),
            self.parent_account_id.as_ref().map(|parent_account_id| {
                ["parentAccountId".to_string(), parent_account_id.to_string()].join(",")
            }),
            self.line_of_business.as_ref().map(|line_of_business| {
                ["lineOfBusiness".to_string(), line_of_business.to_string()].join(",")
            }),
            self.routing_transit_number
                .as_ref()
                .map(|routing_transit_number| {
                    [
                        "routingTransitNumber".to_string(),
                        routing_transit_number.to_string(),
                    ]
                    .join(",")
                }),
            self.interest_rate.as_ref().map(|interest_rate| {
                ["interestRate".to_string(), interest_rate.to_string()].join(",")
            }),
            self.prior_interest_rate
                .as_ref()
                .map(|prior_interest_rate| {
                    [
                        "priorInterestRate".to_string(),
                        prior_interest_rate.to_string(),
                    ]
                    .join(",")
                }),
            self.interest_rate_index
                .as_ref()
                .map(|interest_rate_index| {
                    [
                        "interestRateIndex".to_string(),
                        interest_rate_index.to_string(),
                    ]
                    .join(",")
                }),
            self.early_penalty_flag.as_ref().map(|early_penalty_flag| {
                [
                    "earlyPenaltyFlag".to_string(),
                    early_penalty_flag.to_string(),
                ]
                .join(",")
            }),
            self.transfer_in
                .as_ref()
                .map(|transfer_in| ["transferIn".to_string(), transfer_in.to_string()].join(",")),
            self.transfer_out.as_ref().map(|transfer_out| {
                ["transferOut".to_string(), transfer_out.to_string()].join(",")
            }),
            self.micr_number
                .as_ref()
                .map(|micr_number| ["micrNumber".to_string(), micr_number.to_string()].join(",")),
            self.reward_program_id.as_ref().map(|reward_program_id| {
                ["rewardProgramId".to_string(), reward_program_id.to_string()].join(",")
            }),
            self.transactions_included
                .as_ref()
                .map(|transactions_included| {
                    [
                        "transactionsIncluded".to_string(),
                        transactions_included.to_string(),
                    ]
                    .join(",")
                }),
            self.bank_institution_id
                .as_ref()
                .map(|bank_institution_id| {
                    [
                        "bankInstitutionId".to_string(),
                        bank_institution_id.to_string(),
                    ]
                    .join(",")
                }),
            self.bank_transit_id.as_ref().map(|bank_transit_id| {
                ["bankTransitId".to_string(), bank_transit_id.to_string()].join(",")
            }),
            self.credit_line
                .as_ref()
                .map(|credit_line| ["creditLine".to_string(), credit_line.to_string()].join(",")),
            self.available_credit.as_ref().map(|available_credit| {
                ["availableCredit".to_string(), available_credit.to_string()].join(",")
            }),
            self.next_payment_amount
                .as_ref()
                .map(|next_payment_amount| {
                    [
                        "nextPaymentAmount".to_string(),
                        next_payment_amount.to_string(),
                    ]
                    .join(",")
                }),
            self.principal_balance.as_ref().map(|principal_balance| {
                [
                    "principalBalance".to_string(),
                    principal_balance.to_string(),
                ]
                .join(",")
            }),
            self.current_balance.as_ref().map(|current_balance| {
                ["currentBalance".to_string(), current_balance.to_string()].join(",")
            }),
            self.minimum_payment_amount
                .as_ref()
                .map(|minimum_payment_amount| {
                    [
                        "minimumPaymentAmount".to_string(),
                        minimum_payment_amount.to_string(),
                    ]
                    .join(",")
                }),
            self.last_payment_amount
                .as_ref()
                .map(|last_payment_amount| {
                    [
                        "lastPaymentAmount".to_string(),
                        last_payment_amount.to_string(),
                    ]
                    .join(",")
                }),
            self.past_due_amount.as_ref().map(|past_due_amount| {
                ["pastDueAmount".to_string(), past_due_amount.to_string()].join(",")
            }),
            self.last_stmt_balance.as_ref().map(|last_stmt_balance| {
                ["lastStmtBalance".to_string(), last_stmt_balance.to_string()].join(",")
            }),
            self.purchases_apr.as_ref().map(|purchases_apr| {
                ["purchasesApr".to_string(), purchases_apr.to_string()].join(",")
            }),
            self.advances_apr.as_ref().map(|advances_apr| {
                ["advancesApr".to_string(), advances_apr.to_string()].join(",")
            }),
            self.transfers_apr.as_ref().map(|transfers_apr| {
                ["transfersApr".to_string(), transfers_apr.to_string()].join(",")
            }),
            self.cash_advance_limit.as_ref().map(|cash_advance_limit| {
                [
                    "cashAdvanceLimit".to_string(),
                    cash_advance_limit.to_string(),
                ]
                .join(",")
            }),
            self.available_cash.as_ref().map(|available_cash| {
                ["availableCash".to_string(), available_cash.to_string()].join(",")
            }),
            self.finance_charges.as_ref().map(|finance_charges| {
                ["financeCharges".to_string(), finance_charges.to_string()].join(",")
            }),
            self.card_network.as_ref().map(|card_network| {
                ["cardNetwork".to_string(), card_network.to_string()].join(",")
            }),
            self.cash_advance_balance
                .as_ref()
                .map(|cash_advance_balance| {
                    [
                        "cashAdvanceBalance".to_string(),
                        cash_advance_balance.to_string(),
                    ]
                    .join(",")
                }),
            self.transfer_balance.as_ref().map(|transfer_balance| {
                ["transferBalance".to_string(), transfer_balance.to_string()].join(",")
            }),
            self.ppil_balance.as_ref().map(|ppil_balance| {
                ["ppilBalance".to_string(), ppil_balance.to_string()].join(",")
            }),
            self.under_arbitration.as_ref().map(|under_arbitration| {
                [
                    "underArbitration".to_string(),
                    under_arbitration.to_string(),
                ]
                .join(",")
            }),
            self.fee_schedule.as_ref().map(|fee_schedule| {
                ["feeSchedule".to_string(), fee_schedule.to_string()].join(",")
            }),
            self.ppil_apr
                .as_ref()
                .map(|ppil_apr| ["ppilApr".to_string(), ppil_apr.to_string()].join(",")),
            self.balance_transfers_apr
                .as_ref()
                .map(|balance_transfers_apr| {
                    [
                        "balanceTransfersApr".to_string(),
                        balance_transfers_apr.to_string(),
                    ]
                    .join(",")
                }),
            self.target_rate_sale_apr
                .as_ref()
                .map(|target_rate_sale_apr| {
                    [
                        "targetRateSaleApr".to_string(),
                        target_rate_sale_apr.to_string(),
                    ]
                    .join(",")
                }),
        ];
        write!(
            f,
            "{}",
            params.into_iter().flatten().collect::<Vec<_>>().join(",")
        )
    }
}
/// Converts Query Parameters representation (style=form, explode=false) to a LineOfCreditAccount value
/// as specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde deserializer
impl std::str::FromStr for LineOfCreditAccount {
    type Err = String;
    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        /// An intermediate representation of the struct to use for parsing.
        #[derive(Default)]
        #[allow(dead_code)]
        struct IntermediateRep {
            pub account_category: Vec<crate::types::Object>,
            pub account_id: Vec<String>,
            pub error: Vec<models::Error>,
            pub account_type: Vec<models::AccountType>,
            pub account_number: Vec<String>,
            pub account_number_display: Vec<String>,
            pub product_id: Vec<String>,
            pub product_name: Vec<String>,
            pub nickname: Vec<String>,
            pub status: Vec<models::AccountStatus>,
            pub description: Vec<String>,
            pub account_open_date: Vec<chrono::naive::NaiveDate>,
            pub account_close_date: Vec<chrono::naive::NaiveDate>,
            pub currency: Vec<models::Currency>,
            pub fi_attributes: Vec<Vec<models::FiAttribute>>,
            pub parent_account_id: Vec<String>,
            pub line_of_business: Vec<String>,
            pub line_of_business_type: Vec<models::LineOfBusinessType>,
            pub routing_transit_number: Vec<String>,
            pub balance_type: Vec<models::BalanceType>,
            pub contact: Vec<models::AccountContact>,
            pub interest_rate: Vec<f64>,
            pub interest_rate_type: Vec<models::InterestRateType>,
            pub interest_rate_as_of: Vec<chrono::DateTime<chrono::Utc>>,
            pub prior_interest_rate: Vec<f64>,
            pub interest_rate_index: Vec<String>,
            pub early_penalty_flag: Vec<bool>,
            pub transfer_in: Vec<bool>,
            pub transfer_out: Vec<bool>,
            pub bill_pay_status: Vec<models::AccountBillPayStatus>,
            pub micr_number: Vec<String>,
            pub last_activity_date: Vec<chrono::naive::NaiveDate>,
            pub reward_program_id: Vec<String>,
            pub transactions_included: Vec<bool>,
            pub domicile: Vec<models::Domicile>,
            pub bank_institution_id: Vec<String>,
            pub bank_transit_id: Vec<String>,
            pub bills: Vec<Vec<models::Bills>>,
            pub scheduled_payments: Vec<Vec<models::ScheduledPayments>>,
            pub charged_interest: Vec<models::InterestRate>,
            pub balance_as_of: Vec<chrono::DateTime<chrono::Utc>>,
            pub credit_line: Vec<f64>,
            pub available_credit: Vec<f64>,
            pub next_payment_amount: Vec<f64>,
            pub next_payment_date: Vec<chrono::naive::NaiveDate>,
            pub principal_balance: Vec<f64>,
            pub current_balance: Vec<f64>,
            pub minimum_payment_amount: Vec<f64>,
            pub last_payment_amount: Vec<f64>,
            pub last_payment_date: Vec<chrono::naive::NaiveDate>,
            pub past_due_amount: Vec<f64>,
            pub last_stmt_balance: Vec<f64>,
            pub last_stmt_date: Vec<chrono::naive::NaiveDate>,
            pub statement_amount_due_date: Vec<chrono::naive::NaiveDate>,
            pub purchases_apr: Vec<f64>,
            pub advances_apr: Vec<f64>,
            pub transfers_apr: Vec<f64>,
            pub cash_advance_limit: Vec<f64>,
            pub available_cash: Vec<f64>,
            pub finance_charges: Vec<f64>,
            pub card_network: Vec<String>,
            pub card_art: Vec<models::CardArt>,
            pub cash_advance_balance: Vec<f64>,
            pub transfer_balance: Vec<f64>,
            pub ppil_balance: Vec<f64>,
            pub under_arbitration: Vec<bool>,
            pub fee_schedule: Vec<String>,
            pub ppil_apr: Vec<f64>,
            pub balance_transfers_apr: Vec<f64>,
            pub target_rate_sale_apr: Vec<f64>,
            pub transactions: Vec<Vec<models::LineOfCreditTransaction>>,
        }
        let mut intermediate_rep = IntermediateRep::default();
        let mut string_iter = s.split(',');
        let mut key_result = string_iter.next();
        while key_result.is_some() {
            let val = match string_iter.next() {
                Some(x) => x,
                None => {
                    return std::result::Result::Err(
                        "Missing value while parsing LineOfCreditAccount".to_string(),
                    );
                }
            };
            if let Some(key) = key_result {
                #[allow(clippy::match_single_binding)]
                match key {
                    #[allow(clippy::redundant_clone)]
                    "accountCategory" => intermediate_rep.account_category.push(
                        <crate::types::Object as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "accountId" => intermediate_rep.account_id.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "error" => intermediate_rep.error.push(
                        <models::Error as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "accountType" => intermediate_rep.account_type.push(
                        <models::AccountType as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "accountNumber" => intermediate_rep.account_number.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "accountNumberDisplay" => intermediate_rep.account_number_display.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "productId" => intermediate_rep.product_id.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "productName" => intermediate_rep.product_name.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "nickname" => intermediate_rep.nickname.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "status" => intermediate_rep.status.push(
                        <models::AccountStatus as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "description" => intermediate_rep.description.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "accountOpenDate" => intermediate_rep.account_open_date.push(
                        <chrono::naive::NaiveDate as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "accountCloseDate" => intermediate_rep.account_close_date.push(
                        <chrono::naive::NaiveDate as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "currency" => intermediate_rep.currency.push(
                        <models::Currency as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    "fiAttributes" => {
                        return std::result::Result::Err(
                            "Parsing a container in this style is not supported in LineOfCreditAccount"
                                .to_string(),
                        );
                    }
                    #[allow(clippy::redundant_clone)]
                    "parentAccountId" => intermediate_rep.parent_account_id.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "lineOfBusiness" => intermediate_rep.line_of_business.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "lineOfBusinessType" => intermediate_rep.line_of_business_type.push(
                        <models::LineOfBusinessType as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "routingTransitNumber" => intermediate_rep.routing_transit_number.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "balanceType" => intermediate_rep.balance_type.push(
                        <models::BalanceType as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "contact" => intermediate_rep.contact.push(
                        <models::AccountContact as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "interestRate" => intermediate_rep.interest_rate.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "interestRateType" => intermediate_rep.interest_rate_type.push(
                        <models::InterestRateType as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "interestRateAsOf" => intermediate_rep.interest_rate_as_of.push(
                        <chrono::DateTime<chrono::Utc> as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "priorInterestRate" => intermediate_rep.prior_interest_rate.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "interestRateIndex" => intermediate_rep.interest_rate_index.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "earlyPenaltyFlag" => intermediate_rep.early_penalty_flag.push(
                        <bool as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "transferIn" => intermediate_rep.transfer_in.push(
                        <bool as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "transferOut" => intermediate_rep.transfer_out.push(
                        <bool as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "billPayStatus" => intermediate_rep.bill_pay_status.push(
                        <models::AccountBillPayStatus as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "micrNumber" => intermediate_rep.micr_number.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "lastActivityDate" => intermediate_rep.last_activity_date.push(
                        <chrono::naive::NaiveDate as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "rewardProgramId" => intermediate_rep.reward_program_id.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "transactionsIncluded" => intermediate_rep.transactions_included.push(
                        <bool as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "domicile" => intermediate_rep.domicile.push(
                        <models::Domicile as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "bankInstitutionId" => intermediate_rep.bank_institution_id.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "bankTransitId" => intermediate_rep.bank_transit_id.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    "bills" => {
                        return std::result::Result::Err(
                            "Parsing a container in this style is not supported in LineOfCreditAccount"
                                .to_string(),
                        );
                    }
                    "scheduledPayments" => {
                        return std::result::Result::Err(
                            "Parsing a container in this style is not supported in LineOfCreditAccount"
                                .to_string(),
                        );
                    }
                    #[allow(clippy::redundant_clone)]
                    "chargedInterest" => intermediate_rep.charged_interest.push(
                        <models::InterestRate as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "balanceAsOf" => intermediate_rep.balance_as_of.push(
                        <chrono::DateTime<chrono::Utc> as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "creditLine" => intermediate_rep.credit_line.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "availableCredit" => intermediate_rep.available_credit.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "nextPaymentAmount" => intermediate_rep.next_payment_amount.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "nextPaymentDate" => intermediate_rep.next_payment_date.push(
                        <chrono::naive::NaiveDate as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "principalBalance" => intermediate_rep.principal_balance.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "currentBalance" => intermediate_rep.current_balance.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "minimumPaymentAmount" => intermediate_rep.minimum_payment_amount.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "lastPaymentAmount" => intermediate_rep.last_payment_amount.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "lastPaymentDate" => intermediate_rep.last_payment_date.push(
                        <chrono::naive::NaiveDate as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "pastDueAmount" => intermediate_rep.past_due_amount.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "lastStmtBalance" => intermediate_rep.last_stmt_balance.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "lastStmtDate" => intermediate_rep.last_stmt_date.push(
                        <chrono::naive::NaiveDate as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "statementAmountDueDate" => intermediate_rep.statement_amount_due_date.push(
                        <chrono::naive::NaiveDate as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "purchasesApr" => intermediate_rep.purchases_apr.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "advancesApr" => intermediate_rep.advances_apr.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "transfersApr" => intermediate_rep.transfers_apr.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "cashAdvanceLimit" => intermediate_rep.cash_advance_limit.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "availableCash" => intermediate_rep.available_cash.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "financeCharges" => intermediate_rep.finance_charges.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "cardNetwork" => intermediate_rep.card_network.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "cardArt" => intermediate_rep.card_art.push(
                        <models::CardArt as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "cashAdvanceBalance" => intermediate_rep.cash_advance_balance.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "transferBalance" => intermediate_rep.transfer_balance.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "ppilBalance" => intermediate_rep.ppil_balance.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "underArbitration" => intermediate_rep.under_arbitration.push(
                        <bool as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "feeSchedule" => intermediate_rep.fee_schedule.push(
                        <String as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "ppilApr" => intermediate_rep.ppil_apr.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "balanceTransfersApr" => intermediate_rep.balance_transfers_apr.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "targetRateSaleApr" => intermediate_rep.target_rate_sale_apr.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    "transactions" => {
                        return std::result::Result::Err(
                            "Parsing a container in this style is not supported in LineOfCreditAccount"
                                .to_string(),
                        );
                    }
                    _ => {
                        return std::result::Result::Err(
                            "Unexpected key while parsing LineOfCreditAccount".to_string(),
                        );
                    }
                }
            }
            key_result = string_iter.next();
        }
        std::result::Result::Ok(LineOfCreditAccount {
            account_category: intermediate_rep
                .account_category
                .into_iter()
                .next()
                .ok_or_else(|| "accountCategory missing in LineOfCreditAccount".to_string())?,
            account_id: intermediate_rep.account_id.into_iter().next(),
            error: intermediate_rep.error.into_iter().next(),
            account_type: intermediate_rep.account_type.into_iter().next(),
            account_number: intermediate_rep.account_number.into_iter().next(),
            account_number_display: intermediate_rep.account_number_display.into_iter().next(),
            product_id: intermediate_rep.product_id.into_iter().next(),
            product_name: intermediate_rep.product_name.into_iter().next(),
            nickname: intermediate_rep.nickname.into_iter().next(),
            status: intermediate_rep.status.into_iter().next(),
            description: intermediate_rep.description.into_iter().next(),
            account_open_date: intermediate_rep.account_open_date.into_iter().next(),
            account_close_date: intermediate_rep.account_close_date.into_iter().next(),
            currency: intermediate_rep.currency.into_iter().next(),
            fi_attributes: intermediate_rep.fi_attributes.into_iter().next(),
            parent_account_id: intermediate_rep.parent_account_id.into_iter().next(),
            line_of_business: intermediate_rep.line_of_business.into_iter().next(),
            line_of_business_type: intermediate_rep.line_of_business_type.into_iter().next(),
            routing_transit_number: intermediate_rep.routing_transit_number.into_iter().next(),
            balance_type: intermediate_rep.balance_type.into_iter().next(),
            contact: intermediate_rep.contact.into_iter().next(),
            interest_rate: intermediate_rep.interest_rate.into_iter().next(),
            interest_rate_type: intermediate_rep.interest_rate_type.into_iter().next(),
            interest_rate_as_of: intermediate_rep.interest_rate_as_of.into_iter().next(),
            prior_interest_rate: intermediate_rep.prior_interest_rate.into_iter().next(),
            interest_rate_index: intermediate_rep.interest_rate_index.into_iter().next(),
            early_penalty_flag: intermediate_rep.early_penalty_flag.into_iter().next(),
            transfer_in: intermediate_rep.transfer_in.into_iter().next(),
            transfer_out: intermediate_rep.transfer_out.into_iter().next(),
            bill_pay_status: intermediate_rep.bill_pay_status.into_iter().next(),
            micr_number: intermediate_rep.micr_number.into_iter().next(),
            last_activity_date: intermediate_rep.last_activity_date.into_iter().next(),
            reward_program_id: intermediate_rep.reward_program_id.into_iter().next(),
            transactions_included: intermediate_rep.transactions_included.into_iter().next(),
            domicile: intermediate_rep.domicile.into_iter().next(),
            bank_institution_id: intermediate_rep.bank_institution_id.into_iter().next(),
            bank_transit_id: intermediate_rep.bank_transit_id.into_iter().next(),
            bills: intermediate_rep.bills.into_iter().next(),
            scheduled_payments: intermediate_rep.scheduled_payments.into_iter().next(),
            charged_interest: intermediate_rep.charged_interest.into_iter().next(),
            balance_as_of: intermediate_rep.balance_as_of.into_iter().next(),
            credit_line: intermediate_rep.credit_line.into_iter().next(),
            available_credit: intermediate_rep.available_credit.into_iter().next(),
            next_payment_amount: intermediate_rep.next_payment_amount.into_iter().next(),
            next_payment_date: intermediate_rep.next_payment_date.into_iter().next(),
            principal_balance: intermediate_rep.principal_balance.into_iter().next(),
            current_balance: intermediate_rep.current_balance.into_iter().next(),
            minimum_payment_amount: intermediate_rep.minimum_payment_amount.into_iter().next(),
            last_payment_amount: intermediate_rep.last_payment_amount.into_iter().next(),
            last_payment_date: intermediate_rep.last_payment_date.into_iter().next(),
            past_due_amount: intermediate_rep.past_due_amount.into_iter().next(),
            last_stmt_balance: intermediate_rep.last_stmt_balance.into_iter().next(),
            last_stmt_date: intermediate_rep.last_stmt_date.into_iter().next(),
            statement_amount_due_date: intermediate_rep
                .statement_amount_due_date
                .into_iter()
                .next(),
            purchases_apr: intermediate_rep.purchases_apr.into_iter().next(),
            advances_apr: intermediate_rep.advances_apr.into_iter().next(),
            transfers_apr: intermediate_rep.transfers_apr.into_iter().next(),
            cash_advance_limit: intermediate_rep.cash_advance_limit.into_iter().next(),
            available_cash: intermediate_rep.available_cash.into_iter().next(),
            finance_charges: intermediate_rep.finance_charges.into_iter().next(),
            card_network: intermediate_rep.card_network.into_iter().next(),
            card_art: intermediate_rep.card_art.into_iter().next(),
            cash_advance_balance: intermediate_rep.cash_advance_balance.into_iter().next(),
            transfer_balance: intermediate_rep.transfer_balance.into_iter().next(),
            ppil_balance: intermediate_rep.ppil_balance.into_iter().next(),
            under_arbitration: intermediate_rep.under_arbitration.into_iter().next(),
            fee_schedule: intermediate_rep.fee_schedule.into_iter().next(),
            ppil_apr: intermediate_rep.ppil_apr.into_iter().next(),
            balance_transfers_apr: intermediate_rep.balance_transfers_apr.into_iter().next(),
            target_rate_sale_apr: intermediate_rep.target_rate_sale_apr.into_iter().next(),
            transactions: intermediate_rep.transactions.into_iter().next(),
        })
    }
}
#[cfg(feature = "server")]
impl std::convert::TryFrom<header::IntoHeaderValue<LineOfCreditAccount>> for HeaderValue {
    type Error = String;
    fn try_from(
        hdr_value: header::IntoHeaderValue<LineOfCreditAccount>,
    ) -> std::result::Result<Self, Self::Error> {
        let hdr_value = hdr_value.to_string();
        match HeaderValue::from_str(&hdr_value) {
            std::result::Result::Ok(value) => std::result::Result::Ok(value),
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Invalid header value for LineOfCreditAccount - value: {hdr_value} is invalid {e}"#
            )),
        }
    }
}
#[cfg(feature = "server")]
impl std::convert::TryFrom<HeaderValue> for header::IntoHeaderValue<LineOfCreditAccount> {
    type Error = String;
    fn try_from(hdr_value: HeaderValue) -> std::result::Result<Self, Self::Error> {
        match hdr_value.to_str() {
            std::result::Result::Ok(value) => {
                match <LineOfCreditAccount as std::str::FromStr>::from_str(value) {
                    std::result::Result::Ok(value) => {
                        std::result::Result::Ok(header::IntoHeaderValue(value))
                    }
                    std::result::Result::Err(err) => std::result::Result::Err(format!(
                        r#"Unable to convert header value '{value}' into LineOfCreditAccount - {err}"#
                    )),
                }
            }
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Unable to convert header: {hdr_value:?} to string: {e}"#
            )),
        }
    }
}
/// The static terms and conditions data elements for a loan or line of credit account
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize, validator::Validate)]
#[cfg_attr(feature = "conversion", derive(frunk::LabelledGeneric))]
pub struct LineOfCreditAccountTermsAndConditions {
    /// ISO 8601 full-date in format 'YYYY-MM-DD' according to [IETF RFC 3339](https://datatracker.ietf.org/doc/html/rfc3339.html#section-5.6)
    #[serde(rename = "effectiveDate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub effective_date: Option<chrono::naive::NaiveDate>,
    /// A terms and conditions clause that requires the parties to resolve their disputes through an arbitration process. If `true`, the terms and conditions have an Arbitration Provision
    #[serde(rename = "arbitrationProvision")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub arbitration_provision: Option<bool>,
    /// Fee for replacement of debit or credit card (Rush order?). The value is zero if not charged on this account
    #[serde(rename = "cardReplacementFee")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub card_replacement_fee: Option<f64>,
    /// Fee for paper statements. The value is zero if not charged on this account
    #[serde(rename = "paperStatementsFee")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub paper_statements_fee: Option<f64>,
    /// Fee for ATM withdrawal or advance in account-holder's own country and currency. The value is zero if not charged on this account
    #[serde(rename = "domesticAtmFee")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub domestic_atm_fee: Option<f64>,
    /// Fee for foreign transaction ATM withdrawal or advance in foreign currency. The value is zero if not charged on this account
    #[serde(rename = "foreignAtmForeignCurrencyAdvanceFee")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub foreign_atm_foreign_currency_advance_fee: Option<f64>,
    /// Fee for foreign transaction ATM withdrawal or advance in US Dollars. The value is zero if not charged on this account
    #[serde(rename = "foreignAtmUsDollarAdvanceFee")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub foreign_atm_us_dollar_advance_fee: Option<f64>,
    /// Fee for foreign transaction purchase in foreign currency. The value is zero if not charged on this account
    #[serde(rename = "foreignPurchaseForeignCurrencyFee")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub foreign_purchase_foreign_currency_fee: Option<f64>,
    /// The various maximum amounts on different types of account transactions
    #[serde(rename = "transactionLimits")]
    #[validate(length(min = 1), nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transaction_limits: Option<Vec<models::TransactionLimit>>,
    /// The promotions originally defined in Terms and Conditions or currently active on the account
    #[serde(rename = "promotions")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub promotions: Option<Vec<models::Promotion>>,
    /// Array of Financial institution-specific attributes
    #[serde(rename = "fiAttributes")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fi_attributes: Option<Vec<models::FiAttribute>>,
    /// Fee for annual membership. The value is zero if not charged on this account
    #[serde(rename = "annualMembershipFee")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub annual_membership_fee: Option<f64>,
    /// Fee for travel membership. The value is zero if not charged on this account
    #[serde(rename = "travelMembershipFee")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub travel_membership_fee: Option<f64>,
    /// Annual percentage rate (APR) for Purchases
    #[serde(rename = "purchaseApr")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub purchase_apr: Option<f64>,
    /// Fee for convenience checks (per set). The value is zero if not charged on this account
    #[serde(rename = "convenienceChecksFee")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub convenience_checks_fee: Option<f64>,
    /// Minimum Interest Charge
    #[serde(rename = "minimumInterestCharge")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub minimum_interest_charge: Option<f64>,
    /// Penalty annual percentage rate (APR)
    #[serde(rename = "penaltyApr")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub penalty_apr: Option<f64>,
    /// Whether or not consumer is paying the penalty annual percentage rate (APR)
    #[serde(rename = "penaltyAprApplies")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub penalty_apr_applies: Option<bool>,
    /// Fee for a late payment. The value is zero if not charged on this account
    #[serde(rename = "latePaymentFee")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub late_payment_fee: Option<f64>,
    /// Fee for an overlimit balance. The value is zero if not charged on this account
    #[serde(rename = "overlimitFee")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub overlimit_fee: Option<f64>,
    /// Array of all the different categories of balance transfers and cash advances and their associated annual percentage rates (APRs) and fees
    #[serde(rename = "balanceTransfersAndCashAdvances")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub balance_transfers_and_cash_advances: Option<Vec<models::BalanceTransferOrCashAdvance>>,
}
impl LineOfCreditAccountTermsAndConditions {
    #[allow(clippy::new_without_default, clippy::too_many_arguments)]
    pub fn new() -> LineOfCreditAccountTermsAndConditions {
        LineOfCreditAccountTermsAndConditions {
            effective_date: None,
            arbitration_provision: None,
            card_replacement_fee: Some(0.0),
            paper_statements_fee: Some(0.0),
            domestic_atm_fee: Some(0.0),
            foreign_atm_foreign_currency_advance_fee: Some(0.0),
            foreign_atm_us_dollar_advance_fee: Some(0.0),
            foreign_purchase_foreign_currency_fee: Some(0.0),
            transaction_limits: None,
            promotions: None,
            fi_attributes: None,
            annual_membership_fee: Some(0.0),
            travel_membership_fee: Some(0.0),
            purchase_apr: None,
            convenience_checks_fee: Some(0.0),
            minimum_interest_charge: None,
            penalty_apr: None,
            penalty_apr_applies: None,
            late_payment_fee: Some(0.0),
            overlimit_fee: Some(0.0),
            balance_transfers_and_cash_advances: None,
        }
    }
}
/// Converts the LineOfCreditAccountTermsAndConditions value to the Query Parameters representation (style=form, explode=false)
/// specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde serializer
impl std::fmt::Display for LineOfCreditAccountTermsAndConditions {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let params: Vec<Option<String>> = vec![
            self.arbitration_provision
                .as_ref()
                .map(|arbitration_provision| {
                    [
                        "arbitrationProvision".to_string(),
                        arbitration_provision.to_string(),
                    ]
                    .join(",")
                }),
            self.card_replacement_fee
                .as_ref()
                .map(|card_replacement_fee| {
                    [
                        "cardReplacementFee".to_string(),
                        card_replacement_fee.to_string(),
                    ]
                    .join(",")
                }),
            self.paper_statements_fee
                .as_ref()
                .map(|paper_statements_fee| {
                    [
                        "paperStatementsFee".to_string(),
                        paper_statements_fee.to_string(),
                    ]
                    .join(",")
                }),
            self.domestic_atm_fee.as_ref().map(|domestic_atm_fee| {
                ["domesticAtmFee".to_string(), domestic_atm_fee.to_string()].join(",")
            }),
            self.foreign_atm_foreign_currency_advance_fee.as_ref().map(
                |foreign_atm_foreign_currency_advance_fee| {
                    [
                        "foreignAtmForeignCurrencyAdvanceFee".to_string(),
                        foreign_atm_foreign_currency_advance_fee.to_string(),
                    ]
                    .join(",")
                },
            ),
            self.foreign_atm_us_dollar_advance_fee.as_ref().map(
                |foreign_atm_us_dollar_advance_fee| {
                    [
                        "foreignAtmUsDollarAdvanceFee".to_string(),
                        foreign_atm_us_dollar_advance_fee.to_string(),
                    ]
                    .join(",")
                },
            ),
            self.foreign_purchase_foreign_currency_fee.as_ref().map(
                |foreign_purchase_foreign_currency_fee| {
                    [
                        "foreignPurchaseForeignCurrencyFee".to_string(),
                        foreign_purchase_foreign_currency_fee.to_string(),
                    ]
                    .join(",")
                },
            ),
            self.annual_membership_fee
                .as_ref()
                .map(|annual_membership_fee| {
                    [
                        "annualMembershipFee".to_string(),
                        annual_membership_fee.to_string(),
                    ]
                    .join(",")
                }),
            self.travel_membership_fee
                .as_ref()
                .map(|travel_membership_fee| {
                    [
                        "travelMembershipFee".to_string(),
                        travel_membership_fee.to_string(),
                    ]
                    .join(",")
                }),
            self.purchase_apr.as_ref().map(|purchase_apr| {
                ["purchaseApr".to_string(), purchase_apr.to_string()].join(",")
            }),
            self.convenience_checks_fee
                .as_ref()
                .map(|convenience_checks_fee| {
                    [
                        "convenienceChecksFee".to_string(),
                        convenience_checks_fee.to_string(),
                    ]
                    .join(",")
                }),
            self.minimum_interest_charge
                .as_ref()
                .map(|minimum_interest_charge| {
                    [
                        "minimumInterestCharge".to_string(),
                        minimum_interest_charge.to_string(),
                    ]
                    .join(",")
                }),
            self.penalty_apr
                .as_ref()
                .map(|penalty_apr| ["penaltyApr".to_string(), penalty_apr.to_string()].join(",")),
            self.penalty_apr_applies
                .as_ref()
                .map(|penalty_apr_applies| {
                    [
                        "penaltyAprApplies".to_string(),
                        penalty_apr_applies.to_string(),
                    ]
                    .join(",")
                }),
            self.late_payment_fee.as_ref().map(|late_payment_fee| {
                ["latePaymentFee".to_string(), late_payment_fee.to_string()].join(",")
            }),
            self.overlimit_fee.as_ref().map(|overlimit_fee| {
                ["overlimitFee".to_string(), overlimit_fee.to_string()].join(",")
            }),
        ];
        write!(
            f,
            "{}",
            params.into_iter().flatten().collect::<Vec<_>>().join(",")
        )
    }
}
/// Converts Query Parameters representation (style=form, explode=false) to a LineOfCreditAccountTermsAndConditions value
/// as specified in https://swagger.io/docs/specification/serialization/
/// Should be implemented in a serde deserializer
impl std::str::FromStr for LineOfCreditAccountTermsAndConditions {
    type Err = String;
    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        /// An intermediate representation of the struct to use for parsing.
        #[derive(Default)]
        #[allow(dead_code)]
        struct IntermediateRep {
            pub effective_date: Vec<chrono::naive::NaiveDate>,
            pub arbitration_provision: Vec<bool>,
            pub card_replacement_fee: Vec<f64>,
            pub paper_statements_fee: Vec<f64>,
            pub domestic_atm_fee: Vec<f64>,
            pub foreign_atm_foreign_currency_advance_fee: Vec<f64>,
            pub foreign_atm_us_dollar_advance_fee: Vec<f64>,
            pub foreign_purchase_foreign_currency_fee: Vec<f64>,
            pub transaction_limits: Vec<Vec<models::TransactionLimit>>,
            pub promotions: Vec<Vec<models::Promotion>>,
            pub fi_attributes: Vec<Vec<models::FiAttribute>>,
            pub annual_membership_fee: Vec<f64>,
            pub travel_membership_fee: Vec<f64>,
            pub purchase_apr: Vec<f64>,
            pub convenience_checks_fee: Vec<f64>,
            pub minimum_interest_charge: Vec<f64>,
            pub penalty_apr: Vec<f64>,
            pub penalty_apr_applies: Vec<bool>,
            pub late_payment_fee: Vec<f64>,
            pub overlimit_fee: Vec<f64>,
            pub balance_transfers_and_cash_advances: Vec<Vec<models::BalanceTransferOrCashAdvance>>,
        }
        let mut intermediate_rep = IntermediateRep::default();
        let mut string_iter = s.split(',');
        let mut key_result = string_iter.next();
        while key_result.is_some() {
            let val = match string_iter.next() {
                Some(x) => x,
                None => {
                    return std::result::Result::Err(
                        "Missing value while parsing LineOfCreditAccountTermsAndConditions"
                            .to_string(),
                    );
                }
            };
            if let Some(key) = key_result {
                #[allow(clippy::match_single_binding)]
                match key {
                    #[allow(clippy::redundant_clone)]
                    "effectiveDate" => intermediate_rep.effective_date.push(
                        <chrono::naive::NaiveDate as std::str::FromStr>::from_str(val)
                            .map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "arbitrationProvision" => intermediate_rep.arbitration_provision.push(
                        <bool as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "cardReplacementFee" => intermediate_rep.card_replacement_fee.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "paperStatementsFee" => intermediate_rep.paper_statements_fee.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "domesticAtmFee" => intermediate_rep.domestic_atm_fee.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "foreignAtmForeignCurrencyAdvanceFee" => intermediate_rep
                        .foreign_atm_foreign_currency_advance_fee
                        .push(
                            <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                        ),
                    #[allow(clippy::redundant_clone)]
                    "foreignAtmUsDollarAdvanceFee" => {
                        intermediate_rep.foreign_atm_us_dollar_advance_fee.push(
                            <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                        )
                    }
                    #[allow(clippy::redundant_clone)]
                    "foreignPurchaseForeignCurrencyFee" => {
                        intermediate_rep.foreign_purchase_foreign_currency_fee.push(
                            <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                        )
                    }
                    "transactionLimits" => {
                        return std::result::Result::Err(
                            "Parsing a container in this style is not supported in LineOfCreditAccountTermsAndConditions"
                                .to_string(),
                        );
                    }
                    "promotions" => {
                        return std::result::Result::Err(
                            "Parsing a container in this style is not supported in LineOfCreditAccountTermsAndConditions"
                                .to_string(),
                        );
                    }
                    "fiAttributes" => {
                        return std::result::Result::Err(
                            "Parsing a container in this style is not supported in LineOfCreditAccountTermsAndConditions"
                                .to_string(),
                        );
                    }
                    #[allow(clippy::redundant_clone)]
                    "annualMembershipFee" => intermediate_rep.annual_membership_fee.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "travelMembershipFee" => intermediate_rep.travel_membership_fee.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "purchaseApr" => intermediate_rep.purchase_apr.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "convenienceChecksFee" => intermediate_rep.convenience_checks_fee.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "minimumInterestCharge" => intermediate_rep.minimum_interest_charge.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "penaltyApr" => intermediate_rep.penalty_apr.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "penaltyAprApplies" => intermediate_rep.penalty_apr_applies.push(
                        <bool as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "latePaymentFee" => intermediate_rep.late_payment_fee.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    #[allow(clippy::redundant_clone)]
                    "overlimitFee" => intermediate_rep.overlimit_fee.push(
                        <f64 as std::str::FromStr>::from_str(val).map_err(|x| x.to_string())?,
                    ),
                    "balanceTransfersAndCashAdvances" => {
                        return std::result::Result::Err(
                            "Parsing a container in this style is not supported in LineOfCreditAccountTermsAndConditions"
                                .to_string(),
                        );
                    }
                    _ => {
                        return std::result::Result::Err(
                            "Unexpected key while parsing LineOfCreditAccountTermsAndConditions"
                                .to_string(),
                        );
                    }
                }
            }
            key_result = string_iter.next();
        }
        std::result::Result::Ok(LineOfCreditAccountTermsAndConditions {
            effective_date: intermediate_rep.effective_date.into_iter().next(),
            arbitration_provision: intermediate_rep.arbitration_provision.into_iter().next(),
            card_replacement_fee: intermediate_rep.card_replacement_fee.into_iter().next(),
            paper_statements_fee: intermediate_rep.paper_statements_fee.into_iter().next(),
            domestic_atm_fee: intermediate_rep.domestic_atm_fee.into_iter().next(),
            foreign_atm_foreign_currency_advance_fee: intermediate_rep
                .foreign_atm_foreign_currency_advance_fee
                .into_iter()
                .next(),
            foreign_atm_us_dollar_advance_fee: intermediate_rep
                .foreign_atm_us_dollar_advance_fee
                .into_iter()
                .next(),
            foreign_purchase_foreign_currency_fee: intermediate_rep
                .foreign_purchase_foreign_currency_fee
                .into_iter()
                .next(),
            transaction_limits: intermediate_rep.transaction_limits.into_iter().next(),
            promotions: intermediate_rep.promotions.into_iter().next(),
            fi_attributes: intermediate_rep.fi_attributes.into_iter().next(),
            annual_membership_fee: intermediate_rep.annual_membership_fee.into_iter().next(),
            travel_membership_fee: intermediate_rep.travel_membership_fee.into_iter().next(),
            purchase_apr: intermediate_rep.purchase_apr.into_iter().next(),
            convenience_checks_fee: intermediate_rep.convenience_checks_fee.into_iter().next(),
            minimum_interest_charge: intermediate_rep.minimum_interest_charge.into_iter().next(),
            penalty_apr: intermediate_rep.penalty_apr.into_iter().next(),
            penalty_apr_applies: intermediate_rep.penalty_apr_applies.into_iter().next(),
            late_payment_fee: intermediate_rep.late_payment_fee.into_iter().next(),
            overlimit_fee: intermediate_rep.overlimit_fee.into_iter().next(),
            balance_transfers_and_cash_advances: intermediate_rep
                .balance_transfers_and_cash_advances
                .into_iter()
                .next(),
        })
    }
}
#[cfg(feature = "server")]
impl std::convert::TryFrom<header::IntoHeaderValue<LineOfCreditAccountTermsAndConditions>>
    for HeaderValue
{
    type Error = String;
    fn try_from(
        hdr_value: header::IntoHeaderValue<LineOfCreditAccountTermsAndConditions>,
    ) -> std::result::Result<Self, Self::Error> {
        let hdr_value = hdr_value.to_string();
        match HeaderValue::from_str(&hdr_value) {
            std::result::Result::Ok(value) => std::result::Result::Ok(value),
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Invalid header value for LineOfCreditAccountTermsAndConditions - value: {hdr_value} is invalid {e}"#
            )),
        }
    }
}
#[cfg(feature = "server")]
impl std::convert::TryFrom<HeaderValue>
    for header::IntoHeaderValue<LineOfCreditAccountTermsAndConditions>
{
    type Error = String;
    fn try_from(hdr_value: HeaderValue) -> std::result::Result<Self, Self::Error> {
        match hdr_value.to_str() {
            std::result::Result::Ok(value) => {
                match <LineOfCreditAccountTermsAndConditions as std::str::FromStr>::from_str(value)
                {
                    std::result::Result::Ok(value) => {
                        std::result::Result::Ok(header::IntoHeaderValue(value))
                    }
                    std::result::Result::Err(err) => std::result::Result::Err(format!(
                        r#"Unable to convert header value '{value}' into LineOfCreditAccountTermsAndConditions - {err}"#
                    )),
                }
            }
            std::result::Result::Err(e) => std::result::Result::Err(format!(
                r#"Unable to convert header: {hdr_value:?} to string: {e}"#
            )),
        }
    }
}
/// A line of credit transaction
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize, validator::Validate)]
#[cfg_attr(feature = "conversion", derive(frunk::LabelledGeneric))]
pub struct LineOfCreditTransaction {
    /// Value for a unique identifier
    #[serde(rename = "accountId")]
    #[validate(length(max = 256), custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub account_id: Option<String>,
    /// Value for a unique identifier
    #[serde(rename = "transactionId")]
    #[validate(length(max = 256), custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transaction_id: Option<String>,
    /// ISO 8601 date-time in format 'YYYY-MM-DDThh:mm:ss.nnn[Z|[+|-]hh:mm]' according to [IETF RFC 3339](https://datatracker.ietf.org/doc/html/rfc3339.html#section-5.6)
    #[serde(rename = "postedTimestamp")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub posted_timestamp: Option<chrono::DateTime<chrono::Utc>>,
    /// ISO 8601 date-time in format 'YYYY-MM-DDThh:mm:ss.nnn[Z|[+|-]hh:mm]' according to [IETF RFC 3339](https://datatracker.ietf.org/doc/html/rfc3339.html#section-5.6)
    #[serde(rename = "transactionTimestamp")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transaction_timestamp: Option<chrono::DateTime<chrono::Utc>>,
    /// The description of the transaction, such as information about a merchant's name or place of business in a manner that is user friendly and accessible to the customer. Detailed information on a payee, such as address, can be sent in `transactionPayee`
    #[serde(rename = "description")]
    #[validate(custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// The merchant or individual payee who was involved in the transaction
    #[serde(rename = "transactionPayee")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transaction_payee: Option<models::TransactionPayee>,
    /// DEBIT, CREDIT, MEMO
    #[serde(rename = "debitCreditMemo")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub debit_credit_memo: Option<models::DebitCreditMemo>,
    /// PENDING, MEMO, POSTED, AUTHORIZATION
    #[serde(rename = "status")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<models::TransactionStatus>,
    /// The amount of money in the account currency
    #[serde(rename = "amount")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub amount: Option<f64>,
    /// Rewards earned with this transaction. If data provider does not have rewards data available alongside full Transaction details, instead of including in full `/transactions` response this can be returned as part of `/reward-transactions` endpoint
    #[serde(rename = "reward")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reward: Option<models::TransactionReward>,
    /// Array of FI-specific attributes
    #[serde(rename = "fiAttributes")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fi_attributes: Option<Vec<models::FiAttribute>>,
    /// Links relative to this containing entity
    #[serde(rename = "links")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub links: Option<Vec<models::HateoasLink>>,
    #[serde(rename = "accountCategory")]
    pub account_category: crate::types::Object,
    /// Value for a unique identifier
    #[serde(rename = "referenceTransactionId")]
    #[validate(length(max = 256), custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reference_transaction_id: Option<String>,
    /// The payment card number (e.g. debit, credit or digital), suitably masked, used to originate the transaction. May differ from primary account number as a secondary or employee card or a one-time use number. This is an optional field and won't be returned for certain types of transactions such as cash or check deposits
    #[serde(rename = "cardNumberDisplay")]
    #[validate(custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub card_number_display: Option<String>,
    /// String of maximum length 255
    #[serde(rename = "memo")]
    #[validate(length(max = 255), custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub memo: Option<String>,
    /// Transaction category, preferably MCC or SIC.
    #[serde(rename = "category")]
    #[validate(custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub category: Option<String>,
    /// Transaction category detail specifying the standard of the transaction category. For example, \"MCC\"
    #[serde(rename = "subCategory")]
    #[validate(custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sub_category: Option<String>,
    /// A tracking reference identifier
    #[serde(rename = "reference")]
    #[validate(custom(function = "check_xss_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reference: Option<String>,
    /// The amount of money in the foreign currency
    #[serde(rename = "foreignAmount")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub foreign_amount: Option<f64>,
    /// The ISO 4217 code of the foreign currency
    #[serde(rename = "foreignCurrency")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub foreign_currency: Option<models::Iso4217CurrencyCode>,
    /// Array of Image Identifiers (unique to this transaction) used to retrieve Images of check or transaction receipt
    #[serde(rename = "imageIds")]
    #[validate(custom(function = "check_xss_vec_string"))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub image_ids: Option<Vec<String>>,
    /// Breakdown of the transaction details
    #[serde(rename = "lineItem")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub line_item: Option<Vec<models::LineItem>>,
    /// CHECK, WITHDRAWAL, PAYMENT, FEE, ADJUSTMENT, INTEREST, PURCHASE
    #[serde(rename = "transactionType")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transaction_type: Option<models::LineOfCreditTransactionType>,
    /// Check number
    #[serde(rename = "checkNumber")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub check_number: Option<i32>,
    /// Breakdown of payment details
    #[serde(rename = "paymentDetails")]
    #[validate(nested)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payment_details: Option<models::PaymentDetails>,
}
impl LineOfCreditTransaction {
    #[allow(clippy::new_without_default, clippy::too_many_arguments)]
    pub fn new(account_category: crate::types::Object) -> LineOfCreditTransaction {
        LineOfCreditTransaction {
            account_id: None,
            transaction_id: None,
            posted_timestamp: None,
            transaction_timestamp: None,
            description: None,
            transaction_payee: None,
            debit_credit_memo: None,
            status: None,
            amount: None,
            reward: None,
            fi_attributes: None,
            links: None,
            account_category,
            reference_transaction_id: None,
            card_number_display: None,
            memo: None,
            category: None,
            sub_category: None,
            reference: None,
            foreign_amount: None,
            foreign_currency: None,
            image_ids: None,
            line_item: None,
            transaction_type: None,
            check_number: None,
            payment_details: None,
        }
    }
}
