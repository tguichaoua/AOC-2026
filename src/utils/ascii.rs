use std::fmt::{self, Display, Write};

pub fn fmt_ascii(s: &[u8]) -> impl Display {
    fmt::from_fn(move |f| {
        for c in s {
            f.write_char(*c as char)?;
        }
        Ok(())
    })
}
