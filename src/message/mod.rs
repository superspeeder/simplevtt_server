use bytemuck::Pod;

#[repr(C)]
pub struct MessageHeader {
    pub message_type: u16,
    pub message_length: u16,
    pub timestamp: u64,
}

#[repr(C)]
pub struct Message<T: Sized + Pod> {
    pub header: MessageHeader,
    pub data: T,
}

