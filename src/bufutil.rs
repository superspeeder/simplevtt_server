use std::mem::MaybeUninit;

#[repr(transparent)]
pub struct ByteBuffer<const size: usize> {
    pub bytes: [u8; size],
}

impl<const size: usize> ByteBuffer<size> {
    pub fn new() -> Self {
        unsafe { MaybeUninit::zeroed().assume_init() }
    }

    pub fn as_slice(&self) -> &[u8] {
        self.bytes.as_slice()
    }

    pub fn as_mut_slice(&mut self) -> &mut [u8] {
        self.bytes.as_mut_slice()
    }
}

pub struct ByteBufferReader<'a> {
    bytes: &'a [u8],
    cursor: usize,
}

impl<'a> ByteBufferReader<'a> {
    pub fn new_from_buffer<const size: usize>(buffer: &'a ByteBuffer<size>) -> Self {
        Self::new_from_bytes(buffer.as_slice())
    }

    pub fn new_from_bytes(bytes: &'a [u8]) -> Self {
        Self { bytes, cursor: 0 }
    }

    pub fn seek(&mut self, location: usize) {
        self.cursor = location;
    }

    pub fn rewind(&mut self) {
        self.seek(0);
    }

    pub fn read_u8_at(&self, index: usize) -> u8 {
        self.bytes[index]
    }

    pub fn read_u16_le_at(&self, index: usize) -> u16 {
        self.bytes[index] as u16 | ((self.bytes[index + 1] as u16) << 8)
    }

    pub fn read_u16_be_at(&self, index: usize) -> u16 {
        self.bytes[index + 1] as u16 | ((self.bytes[index] as u16) << 8)
    }

    pub fn read_u32_le_at(&self, index: usize) -> u32 {
        self.bytes[index] as u32 | ((self.bytes[index + 1] as u32) << 8) | ((self.bytes[index + 2] as u32) << 16) | ((self.bytes[index + 3] as u32) << 24)
    }

    pub fn read_u32_be_at(&self, index: usize) -> u32 {
        self.bytes[index + 3] as u32 | ((self.bytes[index + 2] as u32) << 8) | ((self.bytes[index + 1] as u32) << 16) | ((self.bytes[index] as u32) << 24)
    }

    pub fn read_u64_le_at(&self, index: usize) -> u64 {
        self.bytes[index] as u64 | ((self.bytes[index + 1] as u64) << 8) | ((self.bytes[index + 2] as u64) << 16) | ((self.bytes[index + 3] as u64) << 24) | ((self.bytes[index + 4] as u64) << 32) | ((self.bytes[index + 5] as u64) << 40) | ((self.bytes[index + 6] as u64) << 48) | ((self.bytes[index + 7] as u64) << 56)
    }

    pub fn read_u64_be_at(&self, index: usize) -> u64 {
        self.bytes[index + 7] as u64 | ((self.bytes[index + 6] as u64) << 8) | ((self.bytes[index + 5] as u64) << 16) | ((self.bytes[index + 4] as u64) << 24) | ((self.bytes[index + 3] as u64) << 32) | ((self.bytes[index + 2] as u64) << 40) | ((self.bytes[index + 1] as u64) << 48) | ((self.bytes[index] as u64) << 56)
    }

    pub fn read_u8(&mut self) -> u8 {
        let byte = self.read_u8_at(self.cursor);
        self.cursor += 1;
        byte
    }

    pub fn read_u16_le(&mut self) -> u16 {
        let value = self.read_u16_le_at(self.cursor);
        self.cursor += 2;
        value
    }

    pub fn read_u16_be(&mut self) -> u16 {
        let value = self.read_u16_be_at(self.cursor);
        self.cursor += 2;
        value
    }

    pub fn read_u32_le(&mut self) -> u32 {
        let value = self.read_u32_le_at(self.cursor);
        self.cursor += 4;
        value
    }

    pub fn read_u32_be(&mut self) -> u32 {
        let value = self.read_u32_be_at(self.cursor);
        self.cursor += 4;
        value
    }

    pub fn read_u64_le(&mut self) -> u64 {
        let value = self.read_u64_le_at(self.cursor);
        self.cursor += 8;
        value
    }

    pub fn read_u64_be(&mut self) -> u64 {
        let value = self.read_u64_be_at(self.cursor);
        self.cursor += 8;
        value
    }
}
