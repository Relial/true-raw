use bunny_plugin::{GameMode, MhfoInfo};

#[derive(Clone, Copy, Debug)]
pub struct Addresses {
    mhfdat: usize,
}

impl Addresses {
    pub fn new(mhfo_info: MhfoInfo) -> Self {
        let dll = mhfo_info.address;
        match mhfo_info.game_mode {
            GameMode::LowGrade => Self {
                mhfdat: dll + 0x5b4609c,
            },
            GameMode::HighGrade => Self {
                mhfdat: dll + 0xe77dcc4,
            },
        }
    }

    pub fn mhfdat(&self) -> Option<*mut u8> {
        let ptr = unsafe { (self.mhfdat as *mut *mut u8).read() };
        (!ptr.is_null()).then_some(ptr)
    }
}
