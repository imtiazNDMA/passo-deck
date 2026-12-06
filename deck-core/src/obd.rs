//! OBD-II mode 01 requests and ELM327 reply decoding for the phase 1 values.
//!
//! Formulas are the standard SAE J1979 ones; normal ranges for the 1KR-FE are
//! in the Passo wiki page "1KR-FE Live Data Reference".

/// The mode 01 values the phase 1 dashboard reads.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pid {
    EngineLoad,     // 0x04, %
    CoolantTemp,    // 0x05, °C
    ShortFuelTrim,  // 0x06, %
    LongFuelTrim,   // 0x07, %
    ManifoldPress,  // 0x0B, kPa
    EngineRpm,      // 0x0C, rpm
    TimingAdvance,  // 0x0E, ° before TDC
    IntakeAirTemp,  // 0x0F, °C
    DistanceWithMil, // 0x21, km
}

impl Pid {
    pub fn code(self) -> u8 {
        match self {
            Pid::EngineLoad => 0x04,
            Pid::CoolantTemp => 0x05,
            Pid::ShortFuelTrim => 0x06,
            Pid::LongFuelTrim => 0x07,
            Pid::ManifoldPress => 0x0B,
            Pid::EngineRpm => 0x0C,
            Pid::TimingAdvance => 0x0E,
            Pid::IntakeAirTemp => 0x0F,
            Pid::DistanceWithMil => 0x21,
        }
    }

    /// Number of data bytes the ECU returns for this PID.
    fn data_len(self) -> usize {
        match self {
            Pid::EngineRpm | Pid::DistanceWithMil => 2,
            _ => 1,
        }
    }

    /// The command string to send to the ELM327, e.g. `"010C\r"`.
    pub fn request(self) -> String {
        format!("01{:02X}\r", self.code())
    }

    fn decode(self, d: &[u8]) -> f32 {
        let a = d[0] as f32;
        match self {
            Pid::EngineLoad => a * 100.0 / 255.0,
            Pid::CoolantTemp | Pid::IntakeAirTemp => a - 40.0,
            Pid::ShortFuelTrim | Pid::LongFuelTrim => (a - 128.0) * 100.0 / 128.0,
            Pid::ManifoldPress => a,
            Pid::EngineRpm => (a * 256.0 + d[1] as f32) / 4.0,
            Pid::TimingAdvance => a / 2.0 - 64.0,
            Pid::DistanceWithMil => a * 256.0 + d[1] as f32,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ParseError {
    /// The ELM327 answered "NO DATA": the ECU did not reply to this PID.
    NoData,
    /// The reply had no line matching the requested PID, or too few bytes.
    Malformed(String),
}

/// Decode a raw ELM327 reply (echo, spaces, blank lines and the `>` prompt are
/// all tolerated) for `pid` into its physical value.
pub fn parse_response(pid: Pid, raw: &str) -> Result<f32, ParseError> {
    if raw.contains("NO DATA") {
        return Err(ParseError::NoData);
    }
    let want = format!("41{:02X}", pid.code());
    for line in raw.split(['\r', '\n']) {
        let hex: String = line.chars().filter(|c| !c.is_whitespace()).collect();
        let hex = hex.to_ascii_uppercase();
        let Some(data_hex) = hex.strip_prefix(&want) else { continue };
        let bytes: Option<Vec<u8>> = (0..data_hex.len() / 2)
            .map(|i| u8::from_str_radix(&data_hex[i * 2..i * 2 + 2], 16).ok())
            .collect();
        match bytes {
            Some(b) if b.len() >= pid.data_len() => return Ok(pid.decode(&b)),
            _ => return Err(ParseError::Malformed(raw.to_string())),
        }
    }
    Err(ParseError::Malformed(raw.to_string()))
}

/// Decode the reply to `AT RV` (adapter supply voltage), e.g. `"12.6V\r\r>"`.
pub fn parse_voltage(raw: &str) -> Result<f32, ParseError> {
    raw.split(['\r', '\n'])
        .map(|l| l.trim().trim_end_matches('>').trim())
        .find_map(|l| l.strip_suffix(['V', 'v']).and_then(|n| n.trim().parse().ok()))
        .ok_or_else(|| ParseError::Malformed(raw.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: f32, b: f32) -> bool {
        (a - b).abs() < 0.01
    }

    #[test]
    fn request_strings() {
        assert_eq!(Pid::EngineRpm.request(), "010C\r");
        assert_eq!(Pid::CoolantTemp.request(), "0105\r");
        assert_eq!(Pid::DistanceWithMil.request(), "0121\r");
    }

    #[test]
    fn decodes_each_pid() {
        let cases = [
            (Pid::EngineRpm, "41 0C 0B B8", 750.0),       // idle, warm
            (Pid::CoolantTemp, "41 05 7B", 83.0),
            (Pid::EngineLoad, "41 04 FF", 100.0),
            (Pid::ShortFuelTrim, "41 06 80", 0.0),
            (Pid::LongFuelTrim, "41 07 70", -12.5),
            (Pid::ManifoldPress, "41 0B 23", 35.0),
            (Pid::TimingAdvance, "41 0E 8C", 6.0),
            (Pid::IntakeAirTemp, "41 0F 46", 30.0),
            (Pid::DistanceWithMil, "41 21 01 00", 256.0),
        ];
        for (pid, raw, want) in cases {
            let got = parse_response(pid, raw).unwrap();
            assert!(close(got, want), "{pid:?}: got {got}, want {want}");
        }
    }

    #[test]
    fn tolerates_echo_prompt_and_no_spaces() {
        assert!(close(parse_response(Pid::EngineRpm, "010C\r410C0BB8\r\r>").unwrap(), 750.0));
        assert!(close(
            parse_response(Pid::CoolantTemp, "SEARCHING...\r41 05 7B \r\r>").unwrap(),
            83.0
        ));
    }

    #[test]
    fn reports_no_data_and_malformed() {
        assert_eq!(parse_response(Pid::EngineRpm, "NO DATA\r\r>"), Err(ParseError::NoData));
        assert!(matches!(parse_response(Pid::EngineRpm, "41 0C 0B"), Err(ParseError::Malformed(_))));
        assert!(matches!(parse_response(Pid::EngineRpm, "41 05 7B"), Err(ParseError::Malformed(_))));
    }

    #[test]
    fn parses_adapter_voltage() {
        assert!(close(parse_voltage("12.6V\r\r>").unwrap(), 12.6));
        assert!(close(parse_voltage("AT RV\r14.1V\r>").unwrap(), 14.1));
        assert!(parse_voltage("?\r>").is_err());
    }
}
