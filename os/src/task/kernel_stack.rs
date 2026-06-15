use crate::mm::{KERNEL_SPACE, MapPermission, VirtAddr, VirtPageNum};
use crate::config::{PAGE_SIZE, TRAMPOLINE, KERNEL_STACK_SIZE};
use super::PidHandle;

pub struct KernelStack {
    pid: usize,
}

pub fn kernel_stack_position(pid: usize) -> (usize, usize) {
    let top = TRAMPOLINE - pid * (KERNEL_STACK_SIZE + PAGE_SIZE);
    let bottom = top - KERNEL_STACK_SIZE;
    (bottom, top)
}

impl KernelStack {
    pub fn new(pid_handle: &PidHandle) -> Self {
        let pid = pid_handle.0;
        let (bottom, top) = kernel_stack_position(pid);
        KERNEL_SPACE
            .exclusive_access()
            .insert_framed_area(
                bottom.into(),
                top.into(),
                MapPermission::R | MapPermission::W,
            );
        KernelStack { pid }
    }
    pub fn get_top(&self) -> usize {
        let (_, top) = kernel_stack_position(self.pid);
        top
    }
}

impl Drop for KernelStack {
    fn drop(&mut self) {
        let (bottom, _) = kernel_stack_position(self.pid);
        let start_vpn: VirtPageNum = VirtAddr::from(bottom).floor();
        KERNEL_SPACE
            .exclusive_access()
            .remove_area_with_start_vpn(start_vpn);
    }
}
