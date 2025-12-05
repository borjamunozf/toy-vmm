use std::{fs::File, os::fd::{AsRawFd, RawFd}};

use crate::ioctls::{IO, _IOC, _IOC_DIRSHIFT, _IOC_SIZESHIFT, _IOC_TYPESHIFT, _IOC_NONE,_IOC_NRSHIFT};

const KVM_SUBSYSTEM: &'static str = "/dev/kvm";
const KVMIO: u64 = 0xAE;


const KVM_CREATE_VM: u64 = IO!(KVMIO, 0x01);
const KVM_CAP_NR_VCPUS: u64 = 9;
const KVM_CAP_NR_MEMSLOTS: u64 = 10;

#[derive(Debug)]
pub struct KVM {
    handle: File
}

#[derive(Debug)]
pub struct VirtualMachine {
    fd: i32
}

impl KVM {
    pub fn new() -> KVM {
        let f = File::open(KVM_SUBSYSTEM).expect("Could not open KVM Subsystem /dev/kvm");
        return KVM {
            handle: f
        }
    }

    pub fn create_vm(&self) -> Result<VirtualMachine, std::io::Error> {
        let vm_fd: i32 = unsafe { 
            libc::ioctl(self.handle.as_raw_fd(), KVM_CREATE_VM)
        };

        if vm_fd < 0 {
            return Err(std::io::Error::last_os_error());
        }

        Ok(VirtualMachine { fd: vm_fd })
    }


}