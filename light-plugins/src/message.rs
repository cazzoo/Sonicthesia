//! What may be sent to a keyboard.

const MAX_SYSEX_BYTES: usize = 256;

/// One channel message or one SysEx message, nothing else.
pub fn check_message(bytes: &[u8]) -> Result<(), String> {
    let data_ok = |data: &[u8]| data.iter().all(|&b| b < 128);
    let ok = match bytes {
        [240, data @ .., 247] => {
            if bytes.len() > MAX_SYSEX_BYTES {
                return Err("A message holds at most 256 numbers".into());
            }
            data_ok(data)
        }
        [240, ..] => return Err("A message that starts with 240 ends with 247".into()),
        [status @ 128..=239, data @ ..] => {
            // Program change and channel pressure carry one data byte, the rest two.
            let expected = if matches!(status >> 4, 0xC | 0xD) {
                1
            } else {
                2
            };
            if data.len() != expected {
                return Err(format!(
                    "A message starting with {status} holds {} numbers",
                    expected + 1
                ));
            }
            data_ok(data)
        }
        _ => return Err("A message starts with a number from 128 to 240".into()),
    };
    if ok {
        Ok(())
    } else {
        Err("The numbers inside a message go from 0 to 127".into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_channel_and_sysex_messages() {
        for good in [
            &[128, 60, 0][..],
            &[144, 60, 127],
            &[160, 1, 2],
            &[176, 1, 2],
            &[192, 5],
            &[208, 5],
            &[239, 0, 0],
            &[240, 247],
            &[240, 125, 1, 247],
        ] {
            assert_eq!(check_message(good), Ok(()), "{good:?}");
        }
        let mut long = vec![0; 256];
        long[0] = 240;
        long[255] = 247;
        assert_eq!(check_message(&long), Ok(()));
    }

    #[test]
    fn refuses_everything_else() {
        let mut long = vec![0; 257];
        long[0] = 240;
        long[256] = 247;
        for bad in [
            &[][..],
            &[60, 1, 2],
            &[144, 60],
            &[144, 60, 1, 2],
            &[144, 128, 1],
            &[144, 60, 200],
            &[192, 5, 6],
            &[240],
            &[240, 1, 2],
            &[240, 128, 247],
            &[240, 247, 247],
            &[241, 1],
            &[248],
            &[255],
            &long,
        ] {
            assert!(check_message(bad).is_err(), "{bad:?}");
        }
        assert_eq!(
            check_message(&[1]),
            Err("A message starts with a number from 128 to 240".into())
        );
    }
}
