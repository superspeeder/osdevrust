#[allow(dead_code)]
#[repr(packed)]
struct MultibootTagHeader {
    type_: u16,
    flags: u16,
    size: u32,
}

impl MultibootTagHeader {
    pub const fn null() -> Self {
        Self {
            type_: 0,
            flags: 0,
            size: 8,
        }
    }
}


#[allow(dead_code)]
#[repr(packed)]
struct MultibootHeader {
    magic: u32,
    arch: u32,
    header_length: u32,
    checksum: u32,

    null_tag: MultibootTagHeader,
}

const MULTIBOOT_MAGIC: u32 = 0xE85250D6;
const MULTIBOOT_ARCH: u32 = 0x0;
const HEADER_LENGTH: u32 = size_of::<MultibootHeader>() as u32;
const CHECKSUM: u32 = (MULTIBOOT_MAGIC + MULTIBOOT_ARCH + HEADER_LENGTH).wrapping_neg();

#[unsafe(link_section = ".multiboot")]
#[used]
static MULTIBOOT_HEADER: MultibootHeader = MultibootHeader {
    magic: MULTIBOOT_MAGIC,
    arch: MULTIBOOT_ARCH,
    header_length: HEADER_LENGTH,
    checksum: CHECKSUM,
    null_tag: MultibootTagHeader::null(),
};

