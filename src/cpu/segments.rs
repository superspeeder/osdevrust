use x86_64::registers::segmentation::SegmentSelector;

pub const CODE: SegmentSelector = SegmentSelector(0x08);
pub const DATA: SegmentSelector = SegmentSelector(0x10);
