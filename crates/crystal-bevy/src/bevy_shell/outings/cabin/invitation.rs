//! An invitation is a read-only miniature of a home, small enough for one
//! Whisper. A guest can take a return note back to the host. Neither message
//! contains a save slot, account, player ID, balance, inventory or quest flag.
use crystal_core::northstar::{Cabin, Furniture};

pub(super) const LETTERS: &[u8; 32] = b"ABCDEFGHJKLMNPQRSTUVWXYZ23456789";
pub(super) const NOTES: [&str; 6] = [
    "LOVE YOUR STYLE",
    "COZY BY THE FIRE",
    "BEST LAKE VIEW",
    "GREAT COLLECTION",
    "PARTNERS LOOK HAPPY",
    "VISIT ME SOON",
];

pub(super) struct VisitCard {
    pub host: String,
    pub cabin: Cabin,
}

pub(super) enum Mail {
    Visit(VisitCard),
    Thanks {
        host: String,
        guest: String,
        note: usize,
    },
}

pub(super) fn name(text: &str) -> String {
    let clean: String = text
        .to_ascii_uppercase()
        .chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .take(8)
        .collect();
    if clean.is_empty() {
        "TRAINER".into()
    } else {
        clean
    }
}

fn checksum(payload: &str) -> u16 {
    payload
        .bytes()
        .fold(193u16, |acc, b| (acc * 37 + u16::from(b)) % 1021)
}

#[derive(Default)]
struct Writer {
    text: String,
    bits: u16,
    used: u8,
}

impl Writer {
    fn put(&mut self, value: u16, width: u8) {
        self.bits |= value << self.used;
        self.used += width;
        while self.used >= 5 {
            self.text.push(LETTERS[(self.bits & 31) as usize] as char);
            self.used -= 5;
            self.bits >>= 5;
        }
    }

    fn person(&mut self, player: &str) {
        let label = name(player);
        self.put(label.len() as u16 - 1, 3);
        for c in label.bytes() {
            let value = if c.is_ascii_digit() {
                c - b'0' + 26
            } else {
                c - b'A'
            };
            self.put(u16::from(value), 6);
        }
    }

    fn finish(mut self) -> String {
        if self.used > 0 {
            self.text.push(LETTERS[self.bits as usize] as char);
        }
        let check = checksum(&self.text);
        self.text.push(LETTERS[(check >> 5) as usize] as char);
        self.text.push(LETTERS[(check & 31) as usize] as char);
        self.text
    }
}

pub(super) fn invite(player: &str, cabin: &Cabin) -> String {
    let mut out = Writer::default();
    out.put(1, 5);
    out.person(player);
    out.put(u16::from(cabin.plot), 2);
    out.put(u16::from(cabin.rooms), 2);
    for i in 0..usize::from(cabin.rooms) {
        out.put(u16::from(cabin.walls[i]), 3);
        out.put(u16::from(cabin.boards[i]), 3);
        out.put(
            cabin.floor.iter().filter(|p| p.room == i as u8).count() as u16,
            4,
        );
        for item in cabin.floor.iter().filter(|p| p.room == i as u8) {
            out.put(u16::from(item.kind), 5);
            out.put(u16::from(item.y * 9 + item.x), 6);
            out.put(u16::from(item.rotation), 2);
        }
    }
    out.finish()
}

pub(super) fn thanks(host: &str, guest: &str, note: usize) -> String {
    let mut out = Writer::default();
    out.put(2, 5);
    out.person(host);
    out.person(guest);
    out.put(note as u16, 3);
    out.finish()
}

struct Reader<'a> {
    data: &'a [u8],
    bits: u16,
    left: u8,
}

impl Reader<'_> {
    fn take(&mut self, width: u8) -> Option<u8> {
        while self.left < width {
            let (byte, rest) = self.data.split_first()?;
            self.bits |= u16::from(*byte) << self.left;
            self.left += 5;
            self.data = rest;
        }
        let value = self.bits & ((1 << width) - 1);
        self.bits >>= width;
        self.left -= width;
        Some(value as u8)
    }

    fn person(&mut self) -> Option<String> {
        let n = self.take(3)? + 1;
        let mut label = String::new();
        for _ in 0..n {
            label.push(match self.take(6)? {
                value @ 0..=25 => (b'A' + value) as char,
                value @ 26..=35 => (b'0' + value - 26) as char,
                _ => return None,
            });
        }
        Some(label)
    }
}

pub(super) fn decode(text: &str) -> Option<Mail> {
    if !(5..=160).contains(&text.len()) {
        return None;
    }
    let codes = text
        .bytes()
        .map(|b| LETTERS.iter().position(|&l| l == b).map(|n| n as u8))
        .collect::<Option<Vec<_>>>()?;
    let n = codes.len() - 2;
    let check = u16::from(codes[n]) * 32 + u16::from(codes[n + 1]);
    if checksum(&text[..n]) != check {
        return None;
    }
    let mut input = Reader {
        data: &codes[..n],
        bits: 0,
        left: 0,
    };
    let kind = input.take(5)?;
    let host = input.person()?;
    let mail = match kind {
        1 => {
            let mut cabin = Cabin {
                owned: true,
                plot: input.take(2)?,
                rooms: input.take(2)?,
                ..Default::default()
            };
            for room in 0..cabin.rooms {
                let i = room as usize;
                cabin.walls[i] = input.take(3)?;
                cabin.boards[i] = input.take(3)?;
                for _ in 0..input.take(4)? {
                    let kind = input.take(5)?;
                    let cell = input.take(6)?;
                    let rotation = input.take(2)?;
                    *cabin.goods.get_mut(kind as usize)? += 1;
                    cabin.floor.push(Furniture {
                        kind,
                        room,
                        x: cell % 9,
                        y: cell / 9,
                        rotation,
                    });
                }
            }
            cabin.validate().ok()?;
            Mail::Visit(VisitCard { host, cabin })
        }
        2 => {
            let guest = input.person()?;
            let note = input.take(3)? as usize;
            NOTES.get(note)?;
            Mail::Thanks { host, guest, note }
        }
        _ => return None,
    };
    (input.data.is_empty() && input.bits == 0).then_some(mail)
}

#[cfg(target_arch = "wasm32")]
pub(super) fn prompt(code: Option<&str>) -> Option<String> {
    let text = if code.is_some() {
        "Copy this cabin card. Send it to a friend in Whisper. No message is sent automatically."
    } else {
        "Paste a cabin invitation or a thank-you card."
    };
    let result = web_sys::window()?
        .prompt_with_message_and_default(text, code.unwrap_or(""))
        .ok()??;
    if result.len() > 512 {
        return None;
    }
    Some(
        result
            .to_ascii_uppercase()
            .chars()
            .filter(|c| !c.is_whitespace() && *c != '-')
            .collect(),
    )
}

#[cfg(test)]
mod tests {
    use super::{Cabin, Furniture, Mail, decode, invite, thanks};

    #[test]
    fn invitation_only_shares_the_visible_floor_plan() {
        let mut room = Cabin {
            owned: true,
            rooms: 2,
            plot: 1,
            ..Default::default()
        };
        room.floor.push(Furniture {
            kind: 2,
            room: 1,
            x: 7,
            y: 2,
            rotation: 3,
        });
        room.goods[2] = 6;
        room.guestbook.push("PERSONAL NOTE".into());
        let code = invite("River4", &room);
        let Mail::Visit(card) = decode(&code).expect("valid invitation") else {
            panic!("visit");
        };
        assert_eq!(card.host, "RIVER4");
        assert_eq!(card.cabin.floor, room.floor);
        assert_eq!(card.cabin.goods[2], 1);
        assert!(card.cabin.guestbook.is_empty());
        assert!(decode(&code[..code.len() - 1]).is_none());
        assert!(matches!(
            decode(&thanks(&card.host, "Iris", 3)),
            Some(Mail::Thanks { note: 3, .. })
        ));
    }
}
