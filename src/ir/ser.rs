use std::fmt::Write;

use super::ir::*;

pub struct Serial {
    buf: String,
}

impl Serial {
    fn new() -> Self {
        Self { buf: String::new() }
    }

    fn write_uid(&mut self, uid: Uid) {
        write!(self.buf, "%{}", uid.0).unwrap();
    }

    fn write_op(&mut self, op: Op) {
        match op {
            Op::I1(b) => {
                if b {
                    write!(self.buf, "1").unwrap();
                } else {
                    write!(self.buf, "0").unwrap();
                }
            }
            Op::I8(i) => write!(self.buf, "{}", i).unwrap(),
            Op::I32(i) => write!(self.buf, "{}", i).unwrap(),
            Op::Vreg(uid) => self.write_uid(uid),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_op_i1() {
        let mut ser = Serial::new();
        ser.write_op(Op::I1(true));
        assert_eq!(ser.buf, "1");
    }

    #[test]
    fn test_op_i8() {
        let mut ser = Serial::new();
        ser.write_op(Op::I8(42));
        assert_eq!(ser.buf, "42");
    }

    #[test]
    fn test_op_i32() {
        let mut ser = Serial::new();
        ser.write_op(Op::I32(67));
        assert_eq!(ser.buf, "67");
    }

    #[test]
    fn test_op_vreg() {
        let mut ser = Serial::new();
        ser.write_op(Op::Vreg(Uid("t1")));
        assert_eq!(ser.buf, "%t1");
    }
}
