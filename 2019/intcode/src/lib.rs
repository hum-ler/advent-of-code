use std::{
    collections::HashMap,
    mem,
    sync::mpsc::{self, Receiver, Sender},
};

use anyhow::{Context, Result, bail};

#[derive(Default)]
pub struct Intcode {
    program: HashMap<usize, isize>,
    ip: usize,
    rel_base: isize,
    pub input_array: Vec<isize>,
    pub output_array: Vec<isize>,
    input_stream: Option<Receiver<isize>>,
    output_stream: Option<Sender<isize>>,
}

impl Clone for Intcode {
    fn clone(&self) -> Self {
        Self {
            program: self.program.clone(),
            ip: self.ip,
            rel_base: self.rel_base,
            input_array: self.input_array.clone(),
            output_array: self.output_array.clone(),
            input_stream: Default::default(),
            output_stream: Default::default(),
        }
    }
}

impl std::str::FromStr for Intcode {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        let program = s
            .split_terminator(',')
            .enumerate()
            .map(|(index, token)| Ok::<(usize, isize), anyhow::Error>((index, token.parse()?)))
            .collect::<Result<HashMap<_, _>, _>>()?;

        Ok(Self {
            program,
            ..Default::default()
        })
    }
}

impl Intcode {
    /// Creates a new [Intcode] with data channels.
    ///
    /// To use [Intcode] with simple arrays instead, use [Intcode::from_str].
    ///
    /// To use your own data channels, use [Intcode::attach_streams].
    pub fn new(program: &str) -> Result<(Self, Sender<isize>, Receiver<isize>)> {
        let mut intcode = program.parse::<Self>()?;

        let (input_sink, input_stream) = mpsc::channel();
        let (output_sink, output_stream) = mpsc::channel();

        intcode.input_stream = Some(input_stream);
        intcode.output_stream = Some(output_sink);

        Ok((intcode, input_sink, output_stream))
    }

    /// Attaches the given data channels to this [Intcode] (overrides the simple arrays).
    ///
    /// Returns any existing data in the arrays.
    pub fn attach_streams(
        &mut self,
        input_stream: Receiver<isize>,
        output_stream: Sender<isize>,
    ) -> (Vec<isize>, Vec<isize>) {
        self.input_stream = Some(input_stream);
        self.output_stream = Some(output_stream);

        let input_array = mem::take(&mut self.input_array);
        let output_array = mem::take(&mut self.output_array);

        (input_array, output_array)
    }

    /// Detachs any data channels attached to this [Intcode] (falls back to simple arrays).
    pub fn detach_streams(&mut self) {
        self.input_stream = None;
        self.output_stream = None;
    }

    /// Executes the program until completion (opcode = 99).
    pub fn run(&mut self) -> Result<()> {
        loop {
            let opcode = self.get(self.ip);

            match opcode % 100 {
                1 => self.op_add()?,
                2 => self.op_mul()?,
                3 => self.op_input()?,
                4 => self.op_output()?,
                5 => self.op_jump_if_true()?,
                6 => self.op_jump_if_false()?,
                7 => self.op_less_than()?,
                8 => self.op_equals()?,
                9 => self.op_rel_base()?,
                99 => break,
                _ => bail!("Invalid opcode: {}", opcode),
            }
        }

        Ok(())
    }

    /// Gets the param value based on the param mode.
    fn param(&mut self, pos: usize, mode: isize) -> Option<isize> {
        match mode {
            0 => self.pos_mode(pos),
            1 => Some(self.get(pos)),
            2 => self.rel_mode(pos),
            _ => None,
        }
    }

    /// Gets the value at pos as an address based on the address mode.
    fn address(&mut self, pos: usize, mode: isize) -> Option<usize> {
        match mode {
            0 => self.pos_address(pos),
            2 => self.rel_address(pos),
            _ => None,
        }
    }

    /// Gets the value at pos.
    pub fn get(&mut self, pos: usize) -> isize {
        *self.program.entry(pos).or_default()
    }

    /// Sets the value at pos.
    pub fn set(&mut self, pos: usize, value: isize) {
        *self.program.entry(pos).or_default() = value;
    }

    /// Gets the value at pos as an address.
    ///
    /// Return None if value at pos does not convert to usize.
    fn pos_address(&mut self, pos: usize) -> Option<usize> {
        let address = *self.program.entry(pos).or_default();

        (address >= 0).then_some(address as usize)
    }

    /// Gets the value pointed to by the address at pos.
    fn pos_mode(&mut self, pos: usize) -> Option<isize> {
        self.pos_address(pos).map(|pos| self.get(pos))
    }

    /// Use the value at pos as a rel offset to get a rel address.
    fn rel_address(&mut self, pos: usize) -> Option<usize> {
        let address = self.rel_base + self.get(pos);

        (address >= 0).then_some(address as usize)
    }

    /// Gets the value pointed by the rel address at pos.
    fn rel_mode(&mut self, pos: usize) -> Option<isize> {
        self.rel_address(pos).map(|pos| self.get(pos))
    }

    fn op_add(&mut self) -> Result<()> {
        let opcode = self.get(self.ip);

        let param_1 = self
            .param(self.ip + 1, (opcode / 100) % 10)
            .with_context(|| {
                format!(
                    "Cannot get param at pos {} in mode {}",
                    self.ip + 1,
                    (opcode / 100) % 10
                )
            })?;
        let param_2 = self
            .param(self.ip + 2, (opcode / 1000) % 10)
            .with_context(|| {
                format!(
                    "Cannot get param at pos {} in mode {}",
                    self.ip + 2,
                    (opcode / 1000) % 10
                )
            })?;
        let output_pos = self
            .address(self.ip + 3, (opcode / 10000) % 10)
            .with_context(|| format!("Invalid address at pos: {}", self.ip + 3))?;

        self.set(output_pos, param_1 + param_2);
        self.ip += 4;

        Ok(())
    }

    fn op_mul(&mut self) -> Result<()> {
        let opcode = self.get(self.ip);

        let param_1 = self
            .param(self.ip + 1, (opcode / 100) % 10)
            .with_context(|| {
                format!(
                    "Cannot get param at pos {} in mode {}",
                    self.ip + 1,
                    (opcode / 100) % 10
                )
            })?;
        let param_2 = self
            .param(self.ip + 2, (opcode / 1000) % 10)
            .with_context(|| {
                format!(
                    "Cannot get param at pos {} in mode {}",
                    self.ip + 2,
                    (opcode / 1000) % 10
                )
            })?;
        let output_pos = self
            .address(self.ip + 3, (opcode / 10000) % 10)
            .with_context(|| format!("Invalid address at pos: {}", self.ip + 3))?;

        self.set(output_pos, param_1 * param_2);
        self.ip += 4;

        Ok(())
    }

    fn op_input(&mut self) -> Result<()> {
        let opcode = self.get(self.ip);

        let input = if let Some(input_stream) = &self.input_stream {
            // Stream mode

            input_stream.recv()? // this blocks!
        } else {
            // Array mode

            if self.input_array.is_empty() {
                bail!("Reading from empty input");
            }

            self.input_array.remove(0)
        };

        let input_pos = self
            .address(self.ip + 1, (opcode / 100) % 10)
            .with_context(|| format!("Invalid address at pos: {}", self.ip + 1))?;

        self.set(input_pos, input);
        self.ip += 2;

        Ok(())
    }

    fn op_output(&mut self) -> Result<()> {
        let opcode = self.get(self.ip);

        let output = self
            .param(self.ip + 1, (opcode / 100) % 10)
            .with_context(|| {
                format!(
                    "Cannot get param at pos {} in mode {}",
                    self.ip + 1,
                    (opcode / 100) % 10
                )
            })?;

        if let Some(output_stream) = &self.output_stream {
            // Stream mode

            match output_stream.send(output) {
                Ok(_) => {}
                Err(_) => {
                    // Fall back to array.
                    self.output_array.push(output);
                }
            }
        } else {
            // Array mode

            self.output_array.push(output);
        }

        self.ip += 2;

        Ok(())
    }

    fn op_jump_if_true(&mut self) -> Result<()> {
        let opcode = self.get(self.ip);

        let param_1 = self
            .param(self.ip + 1, (opcode / 100) % 10)
            .with_context(|| {
                format!(
                    "Cannot get param at pos {} in mode {}",
                    self.ip + 1,
                    (opcode / 100) % 10
                )
            })?;
        let param_2 = self
            .param(self.ip + 2, (opcode / 1000) % 10)
            .with_context(|| {
                format!(
                    "Cannot get param at pos {} in mode {}",
                    self.ip + 2,
                    (opcode / 1000) % 10
                )
            })?;

        if param_1 != 0 {
            if param_2 < 0 {
                bail!("Invalid new ip value: {}", param_2);
            }

            self.ip = param_2 as usize;
        } else {
            self.ip += 3;
        }

        Ok(())
    }

    fn op_jump_if_false(&mut self) -> Result<()> {
        let opcode = self.get(self.ip);

        let param_1 = self
            .param(self.ip + 1, (opcode / 100) % 10)
            .with_context(|| {
                format!(
                    "Cannot get param at pos {} in mode {}",
                    self.ip + 1,
                    (opcode / 100) % 10
                )
            })?;
        let param_2 = self
            .param(self.ip + 2, (opcode / 1000) % 10)
            .with_context(|| {
                format!(
                    "Cannot get param at pos {} in mode {}",
                    self.ip + 2,
                    (opcode / 1000) % 10
                )
            })?;

        if param_1 == 0 {
            if param_2 < 0 {
                bail!("Invalid new ip value: {}", param_2);
            }

            self.ip = param_2 as usize;
        } else {
            self.ip += 3;
        }

        Ok(())
    }

    fn op_less_than(&mut self) -> Result<()> {
        let opcode = self.get(self.ip);

        let param_1 = self
            .param(self.ip + 1, (opcode / 100) % 10)
            .with_context(|| {
                format!(
                    "Cannot get param at pos {} in mode {}",
                    self.ip + 1,
                    (opcode / 100) % 10
                )
            })?;
        let param_2 = self
            .param(self.ip + 2, (opcode / 1000) % 10)
            .with_context(|| {
                format!(
                    "Cannot get param at pos {} in mode {}",
                    self.ip + 2,
                    (opcode / 1000) % 10
                )
            })?;
        let output_pos = self
            .address(self.ip + 3, (opcode / 10000) % 10)
            .with_context(|| format!("Invalid address at pos: {}", self.ip + 3))?;

        self.set(output_pos, (param_1 < param_2) as isize);
        self.ip += 4;

        Ok(())
    }

    fn op_equals(&mut self) -> Result<()> {
        let opcode = self.get(self.ip);

        let param_1 = self
            .param(self.ip + 1, (opcode / 100) % 10)
            .with_context(|| {
                format!(
                    "Cannot get param at pos {} in mode {}",
                    self.ip + 1,
                    (opcode / 100) % 10
                )
            })?;
        let param_2 = self
            .param(self.ip + 2, (opcode / 1000) % 10)
            .with_context(|| {
                format!(
                    "Cannot get param at pos {} in mode {}",
                    self.ip + 2,
                    (opcode / 1000) % 10
                )
            })?;
        let output_pos = self
            .address(self.ip + 3, (opcode / 10000) % 10)
            .with_context(|| format!("Invalid address at pos: {}", self.ip + 3))?;

        self.set(output_pos, (param_1 == param_2) as isize);
        self.ip += 4;

        Ok(())
    }

    fn op_rel_base(&mut self) -> Result<()> {
        let opcode = self.get(self.ip);

        let offset = self
            .param(self.ip + 1, (opcode / 100) % 10)
            .with_context(|| {
                format!(
                    "Cannot get param at pos {} in mode {}",
                    self.ip + 1,
                    (opcode / 100) % 10
                )
            })?;

        self.rel_base += offset;
        self.ip += 2;

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn smoke() {
        let mut intcode = "1002,4,3,4,33".parse::<Intcode>().unwrap();
        assert_eq!(intcode.get(4), 33);

        let _ = intcode.run();
        assert_eq!(intcode.get(4), 99);
    }

    #[test]
    fn test_add_mul() {
        let mut intcode = "1,9,10,3,2,3,11,0,99,30,40,50".parse::<Intcode>().unwrap();
        let _ = intcode.run();
        assert_eq!(intcode.get(0), 3500);

        let mut intcode = "1,0,0,0,99".parse::<Intcode>().unwrap();
        let _ = intcode.run();
        assert_eq!(intcode.get(0), 2);

        let mut intcode = "2,3,0,3,99".parse::<Intcode>().unwrap();
        let _ = intcode.run();
        assert_eq!(intcode.get(0), 2);

        let mut intcode = "2,4,4,5,99,0".parse::<Intcode>().unwrap();
        let _ = intcode.run();
        assert_eq!(intcode.get(0), 2);

        let mut intcode = "1,1,1,4,99,5,6,0,99".parse::<Intcode>().unwrap();
        let _ = intcode.run();
        assert_eq!(intcode.get(0), 30);
    }

    #[test]
    fn test_equals_less_than_8() {
        // == 8, pos mode.

        let mut intcode = "3,9,8,9,10,9,4,9,99,-1,8".parse::<Intcode>().unwrap();
        intcode.input_array.push(8);
        let _ = intcode.run();
        assert_eq!(intcode.output_array, [1]);

        let mut intcode = "3,9,8,9,10,9,4,9,99,-1,8".parse::<Intcode>().unwrap();
        intcode.input_array.push(7);
        let _ = intcode.run();
        assert_eq!(intcode.output_array, [0]);

        // < 8, pos mode.

        let mut intcode = "3,9,7,9,10,9,4,9,99,-1,8".parse::<Intcode>().unwrap();
        intcode.input_array.push(8);
        let _ = intcode.run();
        assert_eq!(intcode.output_array, [0]);

        let mut intcode = "3,9,7,9,10,9,4,9,99,-1,8".parse::<Intcode>().unwrap();
        intcode.input_array.push(7);
        let _ = intcode.run();
        assert_eq!(intcode.output_array, [1]);

        // == 8, immediate mode.

        let mut intcode = "3,3,1108,-1,8,3,4,3,99".parse::<Intcode>().unwrap();
        intcode.input_array.push(8);
        let _ = intcode.run();
        assert_eq!(intcode.output_array, [1]);

        let mut intcode = "3,3,1108,-1,8,3,4,3,99".parse::<Intcode>().unwrap();
        intcode.input_array.push(7);
        let _ = intcode.run();
        assert_eq!(intcode.output_array, [0]);

        // < 8, immediate mode.

        let mut intcode = "3,3,1107,-1,8,3,4,3,99".parse::<Intcode>().unwrap();
        intcode.input_array.push(8);
        let _ = intcode.run();
        assert_eq!(intcode.output_array, [0]);

        let mut intcode = "3,3,1107,-1,8,3,4,3,99".parse::<Intcode>().unwrap();
        intcode.input_array.push(7);
        let _ = intcode.run();
        assert_eq!(intcode.output_array, [1]);
    }

    #[test]
    fn test_zero_non_zero() {
        // == 0, pos mode.

        let mut intcode = "3,12,6,12,15,1,13,14,13,4,13,99,-1,0,1,9"
            .parse::<Intcode>()
            .unwrap();
        intcode.input_array.push(0);
        let _ = intcode.run();
        assert_eq!(intcode.output_array, [0]);

        let mut intcode = "3,12,6,12,15,1,13,14,13,4,13,99,-1,0,1,9"
            .parse::<Intcode>()
            .unwrap();
        intcode.input_array.push(8);
        let _ = intcode.run();
        assert_eq!(intcode.output_array, [1]);

        // == 0, immediate mode.

        let mut intcode = "3,3,1105,-1,9,1101,0,0,12,4,12,99,1"
            .parse::<Intcode>()
            .unwrap();
        intcode.input_array.push(0);
        let _ = intcode.run();
        assert_eq!(intcode.output_array, [0]);

        let mut intcode = "3,3,1105,-1,9,1101,0,0,12,4,12,99,1"
            .parse::<Intcode>()
            .unwrap();
        intcode.input_array.push(8);
        let _ = intcode.run();
        assert_eq!(intcode.output_array, [1]);
    }

    #[test]
    fn test_cmp_8() {
        let input = r"3,21,1008,21,8,20,1005,20,22,107,8,21,20,1006,20,31,1106,0,36,98,0,0,1002,21,125,20,4,20,1105,1,46,104,999,1105,1,46,1101,1000,1,20,4,20,1105,1,46,98,99";

        let mut intcode = input.parse::<Intcode>().unwrap();
        intcode.input_array.push(7);
        let _ = intcode.run();
        assert_eq!(intcode.output_array, [999]);

        let mut intcode = input.parse::<Intcode>().unwrap();
        intcode.input_array.push(8);
        let _ = intcode.run();
        assert_eq!(intcode.output_array, [1000]);

        let mut intcode = input.parse::<Intcode>().unwrap();
        intcode.input_array.push(9);
        let _ = intcode.run();
        assert_eq!(intcode.output_array, [1001]);
    }

    #[test]
    fn test_rel_mode() {
        let input = "109,1,204,-1,1001,100,1,100,1008,100,16,101,1006,101,0,99";
        let mut intcode = input.parse::<Intcode>().unwrap();
        let _ = intcode.run();
        assert_eq!(
            intcode.output_array,
            [
                109, 1, 204, -1, 1001, 100, 1, 100, 1008, 100, 16, 101, 1006, 101, 0, 99
            ]
        );

        let mut intcode = "1102,34915192,34915192,7,4,7,99,0"
            .parse::<Intcode>()
            .unwrap();
        let _ = intcode.run();
        assert_eq!(intcode.output_array.len(), 1);
        assert_eq!(intcode.output_array[0].ilog10(), 15);

        let mut intcode = "104,1125899906842624,99".parse::<Intcode>().unwrap();
        let _ = intcode.run();
        assert_eq!(intcode.output_array.len(), 1);
        assert_eq!(intcode.output_array[0], 1125899906842624);
    }
}
