

#[derive(Debug)]
pub struct CanFrame {
    pub timestamp: f64,
    pub interface: String,
    pub id : u32,
    pub data : Vec<u8>
}

pub fn parse_line(line: &str)-> Result<CanFrame,String>  {
    let parts: Vec<&str> = line.split_whitespace().collect();
    if parts.len() != 3 {
        return Err("expected 3 fields".to_string());
    }
    let timestamp = parts[0].trim_matches(|c| c == '(' || c == ')').parse::<f64>().map_err(|e| e.to_string())?;
    let interface = parts[1].to_string();
    let (id_str, payload_str) = parts[2].split_once('#').ok_or("missing # in frame".to_string())?;
    let id = u32::from_str_radix(id_str, 16).map_err(|e| e.to_string())?;
    let mut payload: Vec<u8> = Vec::new();
    for chunk in payload_str.as_bytes().chunks(2) {
        let chunk_str = std::str::from_utf8(chunk).map_err(|e| e.to_string())?;// convert chunk to &str
        let byte = u8::from_str_radix(chunk_str, 16).map_err(|e| e.to_string())?;// parse chunk_str as u8 hex
        payload.push(byte);
    }
    Ok(CanFrame { timestamp, interface, id, data: payload })
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_line() {
        let line = "(1700000000.123456) can0 123#DEADBEEF";
        let frame = parse_line(line).unwrap();
        assert_eq!(frame.id, 0x123);
        assert_eq!(frame.data, vec![0xDE, 0xAD, 0xBE, 0xEF]);
    }
}